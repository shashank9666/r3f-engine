import type { ReactNode } from "react";

export type LabCategoryId = "shapes" | "materials" | "controls" | "environment" | "layout" | "assets";

export type LabCell = {
  /** Exact @react-three/drei runtime export name exercised by this demo. */
  name: string;
  title?: string;
  note?: string;
  /** DOM-only demo (hooks, HTML overlays, stats) rendered outside the 3D <View>. */
  dom?: boolean;
  render: () => ReactNode;
};

export type LabCategory = {
  id: LabCategoryId;
  label: string;
  description: string;
  cells: LabCell[];
};

export function cell(name: string, render: () => ReactNode, note?: string, dom = false): LabCell {
  return { name, title: name, note, dom, render };
}
