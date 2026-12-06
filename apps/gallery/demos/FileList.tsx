import { View, signal } from "nsh";
import { FileList } from "ely-nsh";
import { files } from "./files";

export default function FileListDemo() {
  const list = signal(files);
  return (
    <View class="w-full max-w-[480px] h-[420px] gap-9">
      <FileList label="Session files" files={list()} onRemove={({ value: i }: { value: number }) => list.set(list().filter((_, j) => j !== i))} />
    </View>
  );
}
