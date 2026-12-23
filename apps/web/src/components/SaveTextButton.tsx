import { Button, type ButtonVariant } from "@web/components/Button";
import { isApp, saveText } from "@web/device";
import { useTask } from "@web/engine/useTask";
import { saveFile } from "@web/files";
import type { FC } from "react";

type SaveTextButtonProps = {
  text: string;
  name: string;
  label?: string;
  variant?: ButtonVariant;
  /** Not called when the person changed their mind, which only the app can tell. */
  onSaved?: () => void;
};

/** Saves a text as a file, and says where when the app chose the name. */
export const SaveTextButton: FC<SaveTextButtonProps> = ({
  text,
  name,
  label = "Save As File",
  variant,
  onSaved,
}) => {
  const task = useTask<string | undefined>();

  const save = () =>
    task.start(async () => {
      if (!isApp) {
        saveFile(new Blob([text]), name);
        onSaved?.();
        return undefined;
      }
      const done = await saveText(name, text);
      if (!done) return undefined;
      onSaved?.();
      return `Saved as ${done.name} in ${done.place}`;
    });

  return (
    <>
      <Button variant={variant} onClick={save} disabled={task.status === "busy"}>
        {label}
      </Button>
      {task.status === "done" && task.result && (
        <p role="status" className="hint order-last w-full wrap-anywhere">
          {task.result}
        </p>
      )}
      {task.status === "failed" && (
        <p role="alert" className="order-last w-full text-sm text-danger">
          {task.error.message}
        </p>
      )}
    </>
  );
};
