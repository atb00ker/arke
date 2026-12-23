import { Button } from "@web/components/Button";
import { CopyButton } from "@web/components/CopyButton";
import { Icon } from "@web/components/Icon";
import { Failure } from "@web/components/Message";
import { SaveTextButton } from "@web/components/SaveTextButton";
import { type Done, isPhone, show } from "@web/device";
import type { Outcome } from "@web/device/subject";
import { useTask } from "@web/engine/useTask";
import { formatSize, saveFile } from "@web/files";
import type { FC, ReactNode } from "react";

type ResultProps = { title: string; children: ReactNode };

/** What came out, below what went in. */
export const Result: FC<ResultProps> = ({ title, children }) => (
  <div
    role="status"
    // On a phone it is out of sight, above the button that was pressed.
    ref={(result) => result?.scrollIntoView({ block: "nearest" })}
    className="flex flex-col gap-4 border-t border-line pt-4"
  >
    <h2 className="panel-title flex items-center gap-2.5">
      <span className="text-ok">
        <Icon name="check" strokeWidth={3} />
      </span>
      {title}
    </h2>
    {children}
  </div>
);

type TextResultProps = { text: string; fileName: string; code?: boolean };

export const TextResult: FC<TextResultProps> = ({ text, fileName, code = true }) => (
  <>
    <pre className={`code-box ${code ? "" : "font-sans! text-base! wrap-anywhere break-normal!"}`}>
      {text}
    </pre>
    <div className="flex flex-wrap gap-2">
      <CopyButton variant="main" text={text} />
      <SaveTextButton text={text} name={fileName} />
      {code && "share" in navigator && (
        <Button
          onClick={() => {
            // Rejects when the person closes the share sheet, which needs no message.
            navigator.share({ text }).catch(() => {});
          }}
        >
          Share
        </Button>
      )}
    </div>
  </>
);

/** A file to save from the browser, or one that the app has saved already. */
export const FileResult: FC<{ outcome: Outcome }> = ({ outcome }) =>
  "blob" in outcome ? (
    <div className="flex flex-wrap items-center gap-3">
      <NameAndHint name={outcome.name} hint={formatSize(outcome.blob.size)} />
      <Button variant="main" onClick={() => saveFile(outcome.blob, outcome.name)}>
        Save File
      </Button>
    </div>
  ) : (
    <SavedResult done={outcome} />
  );

const NameAndHint: FC<{ name: string; hint: string }> = ({ name, hint }) => (
  <div className="min-w-0 flex-1 basis-40 wrap-anywhere">
    <p className="font-extrabold">{name}</p>
    <p className="hint">{hint}</p>
  </div>
);

const SavedResult: FC<{ done: Done }> = ({ done }) => {
  const task = useTask<void>();
  return (
    <>
      <div className="flex flex-wrap items-center gap-3">
        <NameAndHint name={done.name} hint={`Saved in ${done.place}`} />
        {!(isPhone && done.isFolder) && (
          <Button variant="main" onClick={() => task.start(() => show(done))}>
            {isPhone ? "Share" : "Show In Folder"}
          </Button>
        )}
      </div>
      {task.status === "failed" && <Failure error={task.error} />}
      {done.skipped.length > 0 && (
        <div className="text-sm">
          <p className="font-extrabold">Left Out, Because They Are Links Or Not Files</p>
          <ul className="mt-1 max-h-40 list-inside list-disc overflow-auto text-muted wrap-anywhere">
            {done.skipped.map((name) => (
              <li key={name}>{name}</li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
};
