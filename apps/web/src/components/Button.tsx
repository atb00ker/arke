import { Icon, type IconName } from "@web/components/Icon";
import type { ButtonHTMLAttributes, FC, PropsWithChildren } from "react";

export type ButtonVariant = "main" | "plain" | "quiet";

type ButtonProps = {
  variant?: ButtonVariant;
  icon?: IconName;
  large?: boolean;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  main: "bg-accent text-on-accent font-extrabold hover:opacity-90",
  plain: "border border-line font-bold hover:bg-raised",
  quiet: "font-bold text-accent hover:underline",
};

export const Button: FC<PropsWithChildren<ButtonProps>> = ({
  variant = "plain",
  icon,
  large = false,
  type = "button",
  className = "",
  children,
  ...rest
}) => (
  <button
    type={type}
    className={`flex min-h-11 items-center justify-center gap-2 rounded-[10px] disabled:cursor-not-allowed disabled:opacity-50 ${
      variant === "quiet" ? "px-1" : "px-4"
    } ${large ? "min-h-13 text-[17px]" : "text-[15px]"} ${VARIANT_CLASSES[variant]} ${className}`}
    {...rest}
  >
    {icon && <Icon name={icon} />}
    {children}
  </button>
);
