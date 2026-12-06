import { View } from "nsh";
import { Dropzone } from "ely-nsh";

export default function DropzoneDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Dropzone label="Drop stems" accept={["wav", "aif", "aiff"]} multiple onPick={({ value: paths }: { value: string[] }) => console.log("dropzone pick", paths.join(","))} />
    </View>
  );
}
