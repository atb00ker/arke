import { Button, type ButtonVariant } from "@web/components/Button";
import { type FC, useEffect, useState } from "react";

type CopyButtonProps = { text: string; label?: string; variant?: ButtonVariant };

const LABELS = { copied: "Copied", failed: "Select It And Copy" };

export const CopyButton: FC<CopyButtonProps> = ({ text, label = "Copy", variant }) => {
  const [outcome, setOutcome] = useState<keyof typeof LABELS>();

  useEffect(() => {
    if (!outcome) return;
    const timer = setTimeout(() => setOutcome(undefined), 2500);
    return () => clearTimeout(timer);
  }, [outcome]);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setOutcome("copied");
    } catch {
      setOutcome("failed");
    }
  };

  return (
    <Button variant={variant} onClick={copy}>
      <span aria-live="polite">{outcome ? LABELS[outcome] : label}</span>
    </Button>
  );
};
