import { Icon, type IconName } from "@web/components/Icon";
import { isPhone } from "@web/device";
import type { FC } from "react";
import { Link } from "react-router-dom";

export type ToolbarOption = { to: string; label: string; icon: IconName; active: boolean };

type ToolbarProps = { action?: ToolbarOption[]; content: ToolbarOption[] };

/** What to do, for what. Each combination is a page of its own. */
export const Toolbar: FC<ToolbarProps> = ({ action, content }) => (
  <div className="flex flex-wrap items-center gap-x-3.5 gap-y-2 border-b border-line bg-surface px-4 py-3.5 sm:px-8">
    {action && (
      <>
        <Options label="What To Do" options={action} />
        <span className="hint max-sm:hidden">for</span>
      </>
    )}
    <Options label="For What" options={content} />
  </div>
);

const Options: FC<{ label: string; options: ToolbarOption[] }> = ({ label, options }) => (
  <nav
    aria-label={label}
    className="flex gap-1 rounded-[10px] border border-line p-1 max-sm:flex-1"
  >
    {options.map(({ to, label: name, icon, active }) => (
      <Link
        key={to}
        to={to}
        // Back leads to the start of the phone app, not through what was looked at here.
        replace={isPhone}
        aria-current={active ? "page" : undefined}
        className={`flex min-h-10 items-center justify-center gap-2 rounded-lg px-3 text-[15px] max-sm:flex-1 sm:px-4 ${
          active
            ? "bg-raised font-bold text-accent ring-1 ring-accent ring-inset"
            : "text-muted hover:text-fg"
        }`}
      >
        <Icon name={icon} size={17} />
        {name}
      </Link>
    ))}
  </nav>
);
