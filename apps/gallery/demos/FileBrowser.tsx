import { View, signal } from "nsh";
import { FileBrowser } from "ely-nsh";
import { files } from "./files";

const folder = (name: string) => ({ name, folder: true, size: null });
const file = (f: { name: string; size: number }) => ({ name: f.name, folder: false, size: f.size });
const tree: Record<string, { name: string; folder: boolean; size: number | null }[]> = {
  Sessions: [folder("Stems"), folder("Mixdowns"), ...files.filter((f) => !f.name.includes("stem")).map(file)],
  Stems: files.filter((f) => f.name.includes("stem")).map(file),
  Mixdowns: [],
};

export default function FileBrowserDemo() {
  const path = signal<string[]>(["Sessions"]);
  const chosen = signal<number | null>(null);
  const entries = () => tree[path()[path().length - 1]] ?? [];
  const open = ({ value: i }: { value: number }) => {
    const entry = entries()[i];
    chosen.set(entry.folder ? null : i);
    if (entry.folder) path.set([...path(), entry.name]);
  };
  return (
    <View class="w-full max-w-[480px] h-[480px] gap-9">
      <FileBrowser path={path()} entries={entries()} selected={chosen()} onOpen={open}
        onNavigate={({ value: level }: { value: number }) => { chosen.set(null); path.set(path().slice(0, level + 1)); }} />
    </View>
  );
}
