export const temporalJitter = [
  [0, 0], [.375, .125], [-.375, -.125], [-.125, .375],
  [.125, -.375], [.25, -.25], [-.25, .25], [0, 0],
] as const;

export type TemporalPreviewInput = {
  allowed: boolean; width: number; height: number; epoch: unknown;
  view: ArrayLike<number>; projection: ArrayLike<number>;
};

/** No motion vectors: never mix frames from different camera/scene states. */
export class TemporalPreviewPolicy {
  private before?: TemporalPreviewInput;
  private count = 0;
  reset() { this.before = undefined; this.count = 0; }
  step(input: TemporalPreviewInput) {
    const last = this.before;
    if (!input.allowed || input.width < 1 || input.height < 1 || input.width * input.height > 3840 * 2160) {
      this.reset();
      return { collect: false, index: 0 };
    }
    this.before = { ...input, view: Array.from(input.view), projection: Array.from(input.projection) };
    if (!last || last.epoch !== input.epoch || last.width !== input.width || last.height !== input.height ||
        this.changed(last.view, input.view) || this.changed(last.projection, input.projection)) {
      this.count = 0;
      return { collect: false, index: 0 };
    }
    const index = this.count;
    this.count = Math.min(this.count + 1, temporalJitter.length);
    return { collect: true, index };
  }
  private changed(a: ArrayLike<number>, b: ArrayLike<number>) {
    for (let i = 0; i < a.length; i++)
      if (!Number.isFinite(b[i]) || Math.abs(a[i] - b[i]) > 1e-9) return true;
    return a.length !== b.length;
  }
}
