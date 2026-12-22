import { Icon } from "@web/components/Icon";
import type { FC } from "react";

/** Text to paste or keys to read are small. Anything larger is the wrong file. */
const TEXT_LIMIT = 16 * 1024 * 1024;

type TextFileButtonProps = {
  label: string;
  onText: (text: string, name: string) => void;
  onRefuse: (reason: string) => void;
};

/** Reads a small file as text. */
export const TextFileButton: FC<TextFileButtonProps> = ({ label, onText, onRefuse }) => {
  const read = async (file: File | undefined) => {
    if (!file) return;
    if (file.size > TEXT_LIMIT) {
      onRefuse(`${file.name} is too large to be this.`);
      return;
    }
    try {
      onText(await file.text(), file.name);
    } catch {
      onRefuse(`${file.name} cannot be read.`);
    }
  };

  return (
    <label className="flex min-h-11 items-center gap-2 rounded-[10px] border border-line px-4 text-[15px] font-bold hover:bg-raised has-focus-visible:outline-2 has-focus-visible:outline-accent">
      <Icon name="file" />
      {label}
      <input
        type="file"
        className="sr-only"
        onChange={(event) => {
          read(event.target.files?.[0]);
          event.target.value = "";
        }}
      />
    </label>
  );
};
