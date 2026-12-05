import { View } from "nsh";
import { CodeBlock } from "ely-nsh";

const code = [
  "export stems",
  "format = wav",
  "depth = 24",
  "rate = 48000",
  "tracks = kick, snare, bass, lead",
  "dest = ./stems",
  "normalize = off",
].join("\n");

export default function CodeBlockDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <CodeBlock code={code} />
    </View>
  );
}
