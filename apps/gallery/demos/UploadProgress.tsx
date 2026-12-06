import { View } from "nsh";
import { UploadProgress } from "ely-nsh";
import { files } from "./files";

const uploads = files.map((f, i) => ({ ...f, progress: [1, 0.62, 0.18, 1, 0.4][i], error: "" }));

export default function UploadProgressDemo() {
  return (
    <View class="w-full max-w-[480px] h-[480px] gap-9">
      <UploadProgress label="Session uploads" files={uploads} />
    </View>
  );
}
