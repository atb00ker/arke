import { Icon } from "@web/components/Icon";
import type { EngineError } from "@web/engine";
import type { FC, PropsWithChildren } from "react";

export const Warning: FC<PropsWithChildren> = ({ children }) => (
  <p className="flex gap-2.5 text-sm text-danger">
    <Icon name="warning" />
    <span>{children}</span>
  </p>
);

type FailureProps = { title?: string; error: EngineError };

export const Failure: FC<PropsWithChildren<FailureProps>> = ({ title, error, children }) => (
  <div role="alert" className="flex gap-3 rounded-xl bg-danger-surface p-4 text-[15px]">
    <span className="text-danger">
      <Icon name="warning" size={22} />
    </span>
    <div className="min-w-0 wrap-anywhere">
      {title && <p className="font-extrabold">{title}</p>}
      <p>{error.message}</p>
      {children}
    </div>
  </div>
);
