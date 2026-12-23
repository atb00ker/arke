import { Button } from "@web/components/Button";
import { Failure, Warning } from "@web/components/Message";
import { NewPasswordField } from "@web/components/PasswordField";
import { SaveTextButton } from "@web/components/SaveTextButton";
import { run } from "@web/engine";
import { useTask } from "@web/engine/useTask";
import type { KeyKind, NewKey } from "@web/engine/worker";
import { toFileName } from "@web/files";
import { saveKey } from "@web/keys/store";
import { type FC, type FormEvent, useId, useState } from "react";

const WORDS = {
  lock: {
    title: "Make A Key File",
    explanation:
      "You get two things: a key file, which stays with you, and a lock, which you give to others. What they protect with your lock, only your key file opens.",
    file: "Key File",
    extension: "key",
    loss: "If you lose the key file, everything protected for it is lost. Copy it to a second place, such as a USB stick.",
  },
  signer: {
    title: "Make A Signing Key",
    explanation:
      "You sign with the signing key, which stays with you. Others check your signature with its public part.",
    file: "Signing Key",
    extension: "sign",
    loss: "Whoever gets this file can sign in your name. If you lose it, make a new one and tell people.",
  },
} as const;

type MakeKeyProps = { kind: KeyKind; onDone: () => void };

export const MakeKey: FC<MakeKeyProps> = ({ kind, onDone }) => {
  const words = WORDS[kind];
  const id = useId();
  const [name, setName] = useState("");
  const [withPassword, setWithPassword] = useState(true);
  const [password, setPassword] = useState("");
  const [saved, setSaved] = useState(false);
  const task = useTask<NewKey>();

  const make = (event: FormEvent) => {
    event.preventDefault();
    task.start(() => run("generateKey", kind, withPassword ? password : undefined));
  };

  if (task.status === "done") {
    const key = task.result;
    const remember = () => {
      saveKey({
        publicKey: key.publicKey,
        kind,
        name: name.trim(),
        owner: "me",
        checkCode: key.checkCode,
        savedOn: new Date().toISOString(),
        confirmedOn: null,
      });
      setSaved(true);
    };
    return (
      <div className="flex flex-col gap-4">
        <h2 className="panel-title">Save Your {words.file}</h2>
        <p>
          Arke keeps no copy of it. Save it now
          {withPassword && ", and keep its password in another place"}.
        </p>
        <Warning>{words.loss}</Warning>
        <div className="flex flex-wrap gap-2">
          <SaveTextButton
            text={key.secret}
            name={`${toFileName(name)}.${words.extension}`}
            label={saved ? "Save Another Copy" : `Save ${words.file}`}
            variant={saved ? "plain" : "main"}
            onSaved={remember}
          />
          {saved && (
            <Button variant="main" onClick={onDone}>
              Done
            </Button>
          )}
        </div>
      </div>
    );
  }

  return (
    <form className="flex flex-col gap-4" onSubmit={make}>
      <h2 className="panel-title">{words.title}</h2>
      <p className="hint">{words.explanation}</p>
      <label htmlFor={id} className="field-label">
        Name
      </label>
      <input
        id={id}
        className="field -mt-2"
        value={name}
        maxLength={60}
        required
        pattern=".*\S.*"
        onChange={(event) => setName(event.target.value)}
      />
      <label className="flex items-center gap-2.5">
        <input
          type="checkbox"
          checked={withPassword}
          onChange={(event) => setWithPassword(event.target.checked)}
        />
        Protect The File With A Password
      </label>
      {withPassword ? (
        <NewPasswordField value={password} onChange={setPassword} />
      ) : (
        <p className="hint">Whoever finds the file can use it.</p>
      )}
      {task.status === "failed" && <Failure error={task.error} />}
      <div className="flex flex-wrap gap-2">
        <Button
          type="submit"
          variant="main"
          disabled={task.status === "busy" || (withPassword && !password)}
        >
          {task.status === "busy" ? "Making It…" : words.title}
        </Button>
        <Button onClick={onDone}>Cancel</Button>
      </div>
    </form>
  );
};
