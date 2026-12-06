import { View, signal } from "nsh";
import { ImageUploader } from "ely-nsh";
import knob from "../assets/knob.png";

// A picked path shows through its file: URL.
function url(path: string) {
  if (path.startsWith("file:")) return path;
  const slashed = path.split("\\").join("/");
  return slashed.startsWith("/") ? "file://" + slashed : "file:///" + slashed;
}

export default function ImageUploaderDemo() {
  const shown = signal<typeof knob | string | null>(knob);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ImageUploader label="Session photos" accept={["png", "jpg", "jpeg"]} preview={shown()} onPick={({ value: paths }: { value: string[] }) => shown.set(url(paths[0]))} />
    </View>
  );
}
