import { View } from "nsh";
import { FileCard } from "ely-nsh";
import { files } from "./files";

export default function FileCardDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <FileCard file={files[0]} onRemove={() => console.log("file remove")} />
    </View>
  );
}
