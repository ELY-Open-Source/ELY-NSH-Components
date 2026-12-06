import { View, signal } from "nsh";
import { FileUpload, FileList } from "ely-nsh";

export default function FileUploadDemo() {
  const picked = signal<{ name: string; size: number | null; progress: number | null; error: string }[]>([]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <FileUpload label="Session uploads" multiple
        onPick={({ value: paths }: { value: string[] }) => picked.set([...picked(), ...paths.map((p) => ({ name: decodeURIComponent(p.split(/[\/]/).pop() ?? p), size: null, progress: null, error: "" }))])} />
      <View class="h-[320px]">
        <FileList label="Session files" files={picked()} onRemove={({ value: i }: { value: number }) => picked.set(picked().filter((_, j) => j !== i))} />
      </View>
    </View>
  );
}
