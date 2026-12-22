import type { FC } from "react";

/** The digits two people compare, in groups that are easy to read out. */
export const Digits: FC<{ code: string }> = ({ code }) => (
  <p className="grid grid-cols-3 gap-2" data-testid="digits">
    {code.split(" ").map((group, position) => (
      <span
        // biome-ignore lint/suspicious/noArrayIndexKey: The groups never move and may repeat.
        key={position}
        className="rounded-lg border border-line bg-canvas px-2 py-2 text-center font-mono text-base text-accent"
      >
        {group}
      </span>
    ))}
  </p>
);
