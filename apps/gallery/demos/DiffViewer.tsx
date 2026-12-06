import { View } from "nsh";
import { DiffViewer } from "ely-nsh";

const lines = (s: string) => s.split(" / ").join("\n");

export default function DiffViewerDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <DiffViewer label="Session config"
        oldValue={lines("[session] / tempo = 120 / key = Am / rate = 44100 / depth = 16")}
        newValue={lines("[session] / tempo = 124 / key = Am / rate = 48000 / depth = 16")} />
    </View>
  );
}
