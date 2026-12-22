import type { ReactNode, SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement> & { name: IconName; small?: boolean };

export type IconName =
  | "cube" | "folder" | "user" | "film" | "play" | "pause" | "stop" | "close" | "check"
  | "sliders" | "sparkles" | "sun" | "moon" | "help" | "settings" | "home" | "menu"
  | "chevron" | "upload" | "trash" | "eye" | "layers" | "bolt" | "info" | "alert"
  | "keyboard" | "grid" | "download" | "about" | "cursor" | "move" | "rotate" | "scale" | "camera" | "globe" | "search";

const paths: Record<IconName, ReactNode> = {
  cursor: <><path d="M8 5l11 8-6 1-3 6Z"/><path strokeDasharray="2 2" d="M4 11V4h7M20 17v3h-5"/></>,
  move: <path d="M12 2v20M2 12h20M9 5l3-3 3 3M9 19l3 3 3-3M5 9l-3 3 3 3M19 9l3 3-3 3"/>,
  rotate: <path d="M20 9a8 8 0 0 0-14-3L3 9m0-5v5h5m-4 6a8 8 0 0 0 14 3l3-3m0 5v-5h-5"/>,
  scale: <><path d="M4 4h16v16H4z" strokeDasharray="2 2"/><path d="M4 20l13-13m-5 0h5v5"/></>,
  globe: <><circle cx="12" cy="12" r="9"/><path d="M3 12h18m-9-9c4 4 4 14 0 18m0-18c-4 4-4 14 0 18"/></>,
  camera: <><rect x="3" y="7" width="13" height="11" rx="2"/><path d="M16 11l5-3v9l-5-3"/></>,
  search: <><circle cx="10" cy="10" r="6"/><path d="m14.5 14.5 5 5"/></>,
  cube: <><path d="M12 2 21 7v10l-9 5-9-5V7Z"/><path d="M3 7l9 5 9-5M12 12v10"/></>,
  folder: <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>,
  user: <><circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/></>,
  film: <><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 4v16M17 4v16M3 9h4M3 15h4M17 9h4M17 15h4"/></>,
  play: <path d="M7 4l13 8-13 8Z"/>,
  pause: <><rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/></>,
  stop: <rect x="5" y="5" width="14" height="14" rx="1.5"/>,
  close: <path d="M5 5l14 14M19 5 5 19"/>,
  check: <path d="M4 12.5 9.5 18 20 6"/>,
  sliders: <><path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="2.2" fill="currentColor" stroke="none"/><circle cx="15" cy="17" r="2.2" fill="currentColor" stroke="none"/></>,
  sparkles: <><path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8Z"/><path d="M19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8Z"/></>,
  sun: <><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></>,
  moon: <path d="M20 15.5A8.5 8.5 0 0 1 8.5 4a8.5 8.5 0 1 0 11.5 11.5Z"/>,
  help: <><circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 1 1 4.5 1.5c-.9 1-2 1.4-2 3"/><circle cx="12" cy="17" r=".6" fill="currentColor" stroke="none"/></>,
  settings: <><circle cx="12" cy="12" r="3"/><path d="M12 2v2.5M12 19.5V22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M2 12h2.5M19.5 12H22M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"/></>,
  home: <><path d="m3 11 9-8 9 8"/><path d="M5 10v10h14V10M10 20v-6h4v6"/></>,
  menu: <path d="M4 7h16M4 12h16M4 17h16"/>,
  chevron: <path d="m6 9 6 6 6-6"/>,
  upload: <><path d="M12 16V4M7 9l5-5 5 5"/><path d="M4 16v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/></>,
  trash: <><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/></>,
  eye: <><path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></>,
  layers: <><path d="m12 3 9 5-9 5-9-5Z"/><path d="m3 13 9 5 9-5M3 17l9 5 9-5"/></>,
  bolt: <path d="M13 2 4 14h7l-1 8 10-12h-7Z"/>,
  info: <><circle cx="12" cy="12" r="9"/><path d="M12 11v5"/><circle cx="12" cy="8" r=".6" fill="currentColor" stroke="none"/></>,
  alert: <><path d="M12 3 2 20h20Z"/><path d="M12 9v5"/><circle cx="12" cy="17" r=".6" fill="currentColor" stroke="none"/></>,
  keyboard: <><rect x="2" y="5" width="20" height="14" rx="2"/><path d="M5 9h1M9 9h1M13 9h1M17 9h1M5 13h1M8 13h8M17 13h1M7 16h10"/></>,
  grid: <><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/></>,
  download: <><path d="M12 4v12M7 11l5 5 5-5"/><path d="M4 20h16"/></>,
  about: <><circle cx="12" cy="12" r="9"/><path d="M12 10v6M12 7.5h.01"/></>,
};

export function Icon({ name, small, className = "", ...rest }: IconProps) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true"
      className={`ui-icon${small ? " ui-icon--sm" : ""} ${className}`.trim()} {...rest}>
      {paths[name]}
    </svg>
  );
}
