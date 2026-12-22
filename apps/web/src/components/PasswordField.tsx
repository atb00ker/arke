import { Button } from "@web/components/Button";
import { CopyButton } from "@web/components/CopyButton";
import { run } from "@web/engine";
import { useReading } from "@web/engine/useTask";
import { type FC, useId, useState } from "react";

type PasswordFieldProps = {
  label: string;
  value: string;
  onChange: (value: string) => void;
  invalid?: boolean;
};

export const PasswordField: FC<PasswordFieldProps> = ({ label, value, onChange, invalid }) => {
  const id = useId();
  const [visible, setVisible] = useState(false);

  return (
    <div className="flex flex-col gap-2">
      <label htmlFor={id} className="field-label">
        {label}
      </label>
      <div className="flex gap-2">
        <input
          id={id}
          type={visible ? "text" : "password"}
          className="field aria-invalid:border-danger"
          value={value}
          onChange={(event) => onChange(event.target.value)}
          aria-invalid={invalid}
          autoComplete="off"
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
        />
        <Button aria-pressed={visible} onClick={() => setVisible(!visible)}>
          {visible ? "Hide" : "Show"}
        </Button>
      </div>
    </div>
  );
};

type NewPasswordFieldProps = { value: string; onChange: (value: string) => void };

/** A password to protect with: Arke can make one, and says whether a typed one is good enough. */
export const NewPasswordField: FC<NewPasswordFieldProps> = ({ value, onChange }) => {
  const id = useId();
  const strength = useReading(value ? () => run("isStrongPassword", value) : undefined, value);
  const problem = strength.error?.message;

  const suggest = async () => {
    try {
      onChange(await run("generatePassword"));
    } catch {
      // The same failure shows below the field, and typing a password still works.
    }
  };

  return (
    <div className="flex flex-col gap-2">
      <label htmlFor={id} className="field-label">
        Password
      </label>
      {/* Visible, because a password that nobody can check for mistakes locks people out. */}
      <textarea
        id={id}
        rows={2}
        className="field resize-none font-mono text-[15px]!"
        value={value}
        onChange={(event) => onChange(event.target.value.replace(/[\r\n]/g, ""))}
        autoComplete="off"
        autoCapitalize="none"
        autoCorrect="off"
        spellCheck={false}
      />
      <div className="flex flex-wrap gap-2">
        <Button onClick={suggest}>Make One For Me</Button>
        {value && <CopyButton text={value} />}
      </div>
      <p className="min-h-5 text-sm font-bold" aria-live="polite">
        {problem && <span className="text-danger">{problem}</span>}
        {strength.value === true && <span className="text-ok">Strong</span>}
        {strength.value === false && (
          <span className="text-danger">Too Easy To Guess. Use More Words</span>
        )}
      </p>
    </div>
  );
};
