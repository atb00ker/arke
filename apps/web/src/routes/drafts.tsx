import {
  createContext,
  type FC,
  type PropsWithChildren,
  useCallback,
  useContext,
  useState,
} from "react";

type Drafts = Record<string, string>;

const DraftContext = createContext<[Drafts, (key: string, text: string) => void]>([{}, () => {}]);

/** Keeps typed text while a person looks at another page. In memory only, until the tab closes. */
export const DraftProvider: FC<PropsWithChildren> = ({ children }) => {
  const [drafts, setDrafts] = useState<Drafts>({});
  const change = useCallback(
    (key: string, text: string) => setDrafts((current) => ({ ...current, [key]: text })),
    []
  );
  return <DraftContext value={[drafts, change]}>{children}</DraftContext>;
};

export function useDraft(key: string): [string, (text: string) => void] {
  const [drafts, change] = useContext(DraftContext);
  return [drafts[key] ?? "", (text) => change(key, text)];
}
