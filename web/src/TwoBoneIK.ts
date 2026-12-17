import { MathUtils, Object3D, Quaternion, Vector3 } from "three";

export type RigAxis = "x" | "y" | "z";
export type RigChain = { root: Object3D; middle: Object3D; end: Object3D };

/** A two-segment position solve in preview world space. Keep both bone lengths and
 * preserve the sampled end orientation (e.g. the angle of a planted foot). */
export class TwoBoneIK {
  private a = new Vector3();
  private b = new Vector3();
  private c = new Vector3();
  private direction = new Vector3();
  private bend = new Vector3();
  private desiredB = new Vector3();
  private desiredC = new Vector3();
  private from = new Vector3();
  private to = new Vector3();
  private worldQ = new Quaternion();
  private parentQ = new Quaternion();
  private delta = new Quaternion();
  private endQ = new Quaternion();

  /** No sheared or reflected world transforms. Rigid rotations require a positive uniform scale. */
  private supported(node: Object3D) {
    const m = node.matrixWorld.elements;
    const x = this.from.set(m[0], m[1], m[2]);
    const y = this.to.set(m[4], m[5], m[6]);
    const z = this.desiredB.set(m[8], m[9], m[10]);
    const scale = x.length();
    if (!Number.isFinite(scale) || scale < 1e-8 ||
        Math.abs(y.length() / scale - 1) > 1e-4 ||
        Math.abs(z.length() / scale - 1) > 1e-4) return false;
    x.divideScalar(scale); y.divideScalar(scale); z.divideScalar(scale);
    return Math.abs(x.dot(y)) < 1e-4 && Math.abs(x.dot(z)) < 1e-4 &&
      Math.abs(y.dot(z)) < 1e-4 && x.dot(y.cross(z)) > .999;
  }

  measure({ root, middle, end }: RigChain) {
    end.updateWorldMatrix(true, false);
    if (middle.parent !== root || end.parent !== middle ||
        !this.supported(root) || !this.supported(middle) || !this.supported(end)) return null;
    const a = this.a.setFromMatrixPosition(root.matrixWorld);
    const b = this.b.setFromMatrixPosition(middle.matrixWorld);
    const c = this.c.setFromMatrixPosition(end.matrixWorld);
    const upper = a.distanceTo(b), lower = b.distanceTo(c);
    return Number.isFinite(upper + lower) && upper > 1e-6 && lower > 1e-6 ? { upper, lower } : null;
  }

  /** Use the current bend plane as a pole, or the most perpendicular local basis axis on a straight limb. */
  capturePole(chain: RigChain, pole: Vector3) {
    if (!this.measure(chain)) return false;
    const dir = this.direction.subVectors(this.c, this.a);
    if (dir.lengthSq() < 1e-12) dir.subVectors(this.b, this.a);
    dir.normalize();
    pole.subVectors(this.b, this.a).addScaledVector(dir, -this.from.subVectors(this.b, this.a).dot(dir));
    if (pole.lengthSq() < 1e-10) {
      chain.root.getWorldQuaternion(this.worldQ).invert();
      this.from.copy(dir).applyQuaternion(this.worldQ);
      const { x, y, z } = this.from;
      pole.set(Math.abs(x)<=Math.abs(y) && Math.abs(x)<=Math.abs(z) ? 1 : 0, 0, 0);
      if (!pole.x) pole.set(0, Math.abs(y)<=Math.abs(z) ? 1 : 0, Math.abs(y)<=Math.abs(z) ? 0 : 1);
      pole.applyQuaternion(this.worldQ.invert());
      pole.addScaledVector(dir, -pole.dot(dir));
    }
    pole.normalize();
    return true;
  }

  solve(chain: RigChain, target: Vector3, pole: Vector3, swivelDegrees: number,
        remember: (bone: Object3D) => void): number | null {
    const lengths = this.measure(chain);
    if (!lengths || !Number.isFinite(target.x + target.y + target.z + swivelDegrees)) return null;
    const { root, middle, end } = chain;
    const { upper, lower } = lengths;
    const dir = this.direction.subVectors(target, this.a);
    const requested = dir.length();
    const reach = upper+lower;
    // The epsilon keeps an exactly folded chain from dividing by zero.
    const distance = MathUtils.clamp(requested, Math.max(Math.abs(upper-lower),reach*1e-7),reach);
    if (requested < 1e-8) {
      dir.subVectors(this.c,this.a);
      if (dir.lengthSq() < 1e-12) dir.subVectors(this.b,this.a);
    }
    dir.normalize();
    const bend = this.bend.copy(pole).addScaledVector(dir, -pole.dot(dir));
    if (bend.lengthSq() < 1e-10) {
      bend.set(Math.abs(dir.y) < .8 ? 0 : 1, Math.abs(dir.y) < .8 ? 1 : 0, 0);
      bend.addScaledVector(dir,-bend.dot(dir));
    }
    bend.normalize().applyAxisAngle(dir,MathUtils.degToRad(swivelDegrees));
    const along = (upper*upper - lower*lower + distance*distance)/(2*distance);
    const height = Math.sqrt(Math.max(0, upper*upper - along*along));
    this.desiredB.copy(this.a).addScaledVector(dir,along).addScaledVector(bend,height);
    this.desiredC.copy(this.a).addScaledVector(dir,distance);

    end.getWorldQuaternion(this.endQ);
    remember(root); remember(middle); remember(end);
    this.aim(root,this.a,this.b,this.desiredB);
    middle.getWorldPosition(this.b);
    end.getWorldPosition(this.c);
    this.aim(middle,this.b,this.c,this.desiredC);
    this.setWorldRotation(end,this.endQ);
    return end.getWorldPosition(this.c).distanceTo(target);
  }

  private aim(node: Object3D, joint: Vector3, oldChild: Vector3, newChild: Vector3) {
    this.from.subVectors(oldChild,joint).normalize();
    this.to.subVectors(newChild,joint).normalize();
    this.delta.setFromUnitVectors(this.from,this.to);
    node.getWorldQuaternion(this.worldQ).premultiply(this.delta);
    this.setWorldRotation(node,this.worldQ);
  }

  private setWorldRotation(node: Object3D, world: Quaternion) {
    if (node.parent) node.parent.getWorldQuaternion(this.parentQ).invert();
    else this.parentQ.identity();
    node.quaternion.copy(this.parentQ.multiply(world)).normalize();
  }
}
