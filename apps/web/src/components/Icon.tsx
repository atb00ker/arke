import type { FC } from "react";

const PATHS = {
  lock: [
    "M7 11h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2Z",
    "M8 11V8a4 4 0 0 1 8 0v3",
  ],
  unlock: [
    "M7 11h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-6a2 2 0 0 1 2-2Z",
    "M8 11V8a4 4 0 0 1 7.5-2",
  ],
  sign: ["M4 18c3-1 4-4 6-4s2 3 4 3 3-2 6-6", "M4 21h16"],
  shield: ["M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6l7-3Z", "m9 12 2 2 4-4"],
  text: ["M5 6h14M5 11h14M5 16h9"],
  file: ["M6 2h9l5 5v15H6z", "M14 2v6h6"],
  folder: ["M3 6h6l2 2h10v11H3z"],
  back: ["m15 5-7 7 7 7"],
  check: ["m5 12 5 5 9-10"],
  warning: ["M12 3 2 21h20L12 3Z", "M12 10v5M12 18h.01"],
  more: ["M12 5h.01M12 12h.01M12 19h.01"],
  close: ["M6 6l12 12M18 6 6 18"],
} as const;

export type IconName = keyof typeof PATHS;

type IconProps = { name: IconName; size?: number; strokeWidth?: number };

export const Icon: FC<IconProps> = ({ name, size = 18, strokeWidth = 2 }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth={strokeWidth}
    strokeLinecap="round"
    strokeLinejoin="round"
    className="shrink-0"
    aria-hidden="true"
  >
    {PATHS[name].map((path) => (
      <path key={path} d={path} />
    ))}
  </svg>
);
