import { View, signal } from "nsh";
import { AttachmentBar } from "ely-nsh";
import { files } from "./files";

export default function AttachmentBarDemo() {
  const list = signal(files.slice(0, 3));
  return (
    <View class="w-full max-w-[480px] gap-9">
      <AttachmentBar label="Session files" files={list()} onRemove={({ value: i }: { value: number }) => list.set(list().filter((_, j) => j !== i))} />
    </View>
  );
}
