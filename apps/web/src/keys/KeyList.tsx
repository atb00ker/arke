import { Button } from "@web/components/Button";
import { CopyButton } from "@web/components/CopyButton";
import { Digits } from "@web/components/Digits";
import { Icon } from "@web/components/Icon";
import { SaveTextButton } from "@web/components/SaveTextButton";
import { isApp } from "@web/device";
import { toFileName } from "@web/files";
import {
  confirmKey,
  formatDate,
  isConfirmed,
  removeKey,
  type SavedKey,
  savedKeys,
} from "@web/keys/store";
import { type FC, useState } from "react";

const PUBLIC_PART = { lock: "Your Lock", signer: "The Public Part" };
const EXTENSION = { lock: "key.pub", signer: "sign.pub" };

type KeyListProps = { onMakeLock: () => void; onMakeSigner: () => void; onAdd: () => void };

export const KeyList: FC<KeyListProps> = ({ onMakeLock, onMakeSigner, onAdd }) => {
  const keys = savedKeys.use();
  const mine = keys.filter((key) => key.owner === "me");
  const others = keys.filter((key) => key.owner === "other");

  return (
    <div className="flex flex-col gap-4">
      <h2 className="panel-title">Keys</h2>
      <div className="flex flex-wrap gap-2">
        <Button variant="main" icon="lock" onClick={onMakeLock}>
          Make A Key File
        </Button>
        <span data-accent="sign" className="flex">
          <Button variant="main" icon="sign" onClick={onMakeSigner}>
            Make A Signing Key
          </Button>
        </span>
        <Button onClick={onAdd}>Add Someone's Key</Button>
      </div>
      <KeyGroup title="Your Keys" keys={mine} empty="You have not made a key yet." />
      <KeyGroup
        title="Keys From Other People"
        keys={others}
        empty="Nobody's key is here yet. Ask for their lock to protect things for them."
      />
      <p className="hint">
        {isApp ? "Arke" : "This browser"} remembers names and public parts only. Your key files are
        where you saved them.
      </p>
    </div>
  );
};

type KeyGroupProps = { title: string; keys: SavedKey[]; empty: string };

const KeyGroup: FC<KeyGroupProps> = ({ title, keys, empty }) => (
  <section className="rounded-xl border border-line">
    <h3 className="field-label px-3.5 py-2.5">{title}</h3>
    {keys.length === 0 && <p className="hint border-t border-line px-3.5 py-3">{empty}</p>}
    <ul>
      {keys.map((key) => (
        <KeyRow key={key.publicKey} saved={key} />
      ))}
    </ul>
  </section>
);

const KeyRow: FC<{ saved: SavedKey }> = ({ saved }) => {
  const [open, setOpen] = useState(false);
  const [removing, setRemoving] = useState(false);
  const mine = saved.owner === "me";

  return (
    <li className="border-t border-line px-3.5 py-3">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <div className="min-w-0 flex-1 basis-40">
          <p className="font-extrabold wrap-anywhere">{saved.name}</p>
          <p className="text-[13px] text-muted">
            {mine ? "Made" : "Added"} {formatDate(saved.savedOn)}
          </p>
        </div>
        <span
          data-accent={saved.kind === "lock" ? "protect" : "sign"}
          className="rounded-full bg-accent px-2.5 py-0.5 text-[13px] font-extrabold text-on-accent"
        >
          {saved.kind === "lock" ? "Locking" : "Signing"}
        </span>
        {!mine && (
          <span
            className={`flex items-center gap-1.5 text-sm font-bold ${isConfirmed(saved) ? "text-ok" : "text-danger"}`}
          >
            <Icon name={isConfirmed(saved) ? "check" : "warning"} size={16} />
            {isConfirmed(saved) ? "Confirmed" : "Not Confirmed"}
          </span>
        )}
        <Button aria-expanded={open} onClick={() => setOpen(!open)}>
          {mine ? "Share" : isConfirmed(saved) ? "Details" : "Confirm"}
        </Button>
      </div>
      {open && (
        <div className="mt-3 flex flex-col gap-3">
          <p className="hint">
            {mine
              ? `Send ${PUBLIC_PART[saved.kind].toLowerCase()} to anyone. It opens and signs nothing. They can call you to compare these digits.`
              : `Call ${saved.name} and compare these digits with the ones Arke shows them.`}
          </p>
          <Digits code={saved.checkCode} />
          <div className="flex flex-wrap gap-2">
            {mine && (
              <>
                <CopyButton text={saved.publicKey} label={`Copy ${PUBLIC_PART[saved.kind]}`} />
                <SaveTextButton
                  text={saved.publicKey}
                  name={`${toFileName(saved.name)}.${EXTENSION[saved.kind]}`}
                />
              </>
            )}
            {!isConfirmed(saved) && (
              <Button variant="main" onClick={() => confirmKey(saved.publicKey)}>
                They Match
              </Button>
            )}
            <Button
              onClick={() => (removing ? removeKey(saved.publicKey) : setRemoving(true))}
              onBlur={() => setRemoving(false)}
            >
              {removing ? "Really Remove?" : "Remove From List"}
            </Button>
          </div>
        </div>
      )}
    </li>
  );
};
