import { signal, View } from "nsh";
import { CodeEditor } from "ely-nsh";

const source = `fn fade(gain: f32, t: f32) -> f32 {
    gain * (1.0 - t).clamp(0.0, 1.0)
}`;

export default function CodeEditorDemo() {
  const code = signal(source);
  return (
    <View class="w-full max-w-[560px] h-[240px]">
      <CodeEditor label="Fade function" value={code()} language="rust" onChange={({ value }) => code.set(value)} />
    </View>
  );
}
