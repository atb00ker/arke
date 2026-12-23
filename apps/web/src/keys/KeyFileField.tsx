import { PasswordField } from "@web/components/PasswordField";
import { TextFileButton } from "@web/components/TextFileButton";
import { run } from "@web/engine";
import { useReading } from "@web/engine/useTask";
import type { KeyFile } from "@web/engine/worker";
import { type FC, useState } from "react";

export type ChosenKeyFile = KeyFile & { name: string };

type KeyFileFieldProps = {
  label: string;
  value: ChosenKeyFile | undefined;
  onChange: (value: ChosenKeyFile) => void;
};

/** The secret file a person keeps. It is read for this one use and never stored. */
export const KeyFileField: FC<KeyFileFieldProps> = ({ label, value, onChange }) => {
  const [refused, setRefused] = useState<string>();
  const text = value?.text;
  const needsPassword = useReading(
    text === undefined ? undefined : () => run("keyNeedsPassword", text),
    text
  );

  return (
    <div className="flex flex-col gap-2">
      <p className="field-label">{label}</p>
      {value && <p className="truncate font-extrabold">{value.name}</p>}
      <TextFileButton
        label={value ? "Change Key File" : "Choose Key File"}
        onText={(chosen, name) => {
          setRefused(undefined);
          onChange({ text: chosen, name, password: undefined });
        }}
        onRefuse={setRefused}
      />
      {refused && (
        <p role="alert" className="text-sm text-danger">
          {refused}
        </p>
      )}
      {value && needsPassword.value && (
        <PasswordField
          label="Password Of The File"
          value={value.password ?? ""}
          onChange={(password) => onChange({ ...value, password: password || undefined })}
        />
      )}
    </div>
  );
};
