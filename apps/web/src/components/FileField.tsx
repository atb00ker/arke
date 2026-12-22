import { Icon } from "@web/components/Icon";
import { FILE_LIMIT, formatSize } from "@web/files";
import { type FC, useId, useState } from "react";

type FileFieldProps = {
  label: string;
  file: File | undefined;
  onChange: (file: File) => void;
  hint?: string;
};

/** Takes a file from a click or a drop. */
export const FileField: FC<FileFieldProps> = ({ label, file, onChange, hint }) => {
  const id = useId();
  const [refused, setRefused] = useState<string>();
  const [hovered, setHovered] = useState(false);

  const take = (files: FileList | null) => {
    const chosen = files?.[0];
    if (!chosen) return;
    if (chosen.size > FILE_LIMIT) {
      setRefused(
        `${chosen.name} is larger than ${formatSize(FILE_LIMIT)}, too large for a web page. Use the Arke command line tool for it.`
      );
      return;
    }
    setRefused(undefined);
    onChange(chosen);
  };

  return (
    <div className="flex min-w-0 flex-col gap-2">
      <label
        htmlFor={id}
        onDragOver={(event) => {
          event.preventDefault();
          setHovered(true);
        }}
        onDragLeave={() => setHovered(false)}
        onDrop={(event) => {
          event.preventDefault();
          setHovered(false);
          take(event.dataTransfer.files);
        }}
        className={`flex items-center gap-3 rounded-[10px] border bg-canvas px-3.5 has-focus-visible:outline-2 has-focus-visible:outline-accent ${
          file ? "py-3" : "min-h-32 border-dashed py-6"
        } ${hovered ? "border-accent" : "border-line"}`}
      >
        <span className="text-muted">
          <Icon name="file" size={26} />
        </span>
        <span className="min-w-0 flex-1">
          <span className="block truncate font-extrabold">{file?.name ?? label}</span>
          <span className="hint">{file ? formatSize(file.size) : (hint ?? "Or drop it here")}</span>
        </span>
        <span className="flex min-h-11 items-center rounded-[10px] border border-line px-4 text-[15px] font-bold">
          {file ? "Change" : "Choose"}
        </span>
        <input
          id={id}
          type="file"
          aria-label={label}
          className="sr-only"
          onChange={(event) => {
            take(event.target.files);
            // Choosing the same file again has to count, after it changed on the disk.
            event.target.value = "";
          }}
        />
      </label>
      {refused && (
        <p role="alert" className="text-sm text-danger">
          {refused}
        </p>
      )}
    </div>
  );
};
