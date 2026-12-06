import { signal, View } from "nsh";
import { TerminalView, type LogLevel } from "ely-nsh";

const output = ["$ export night-drive --format wav", "Reading 12 tracks", "Rendering at 48 kHz", "Writing night-drive.wav", "Done in 4.2 s"];
const stamp = (i: number) => `00:0${Math.floor(i / 10)}.${i % 10}`;

export default function TerminalViewDemo() {
  const lines = signal(output.map((message, i) => ({ time: stamp(i), level: "info" as LogLevel, message })));
  return (
    <View class="w-full max-w-[720px]" style={{ height: 320 }}>
      <TerminalView
        label="Export log"
        lines={lines()}
        onCommand={({ value }) => lines.set([...lines(), { time: stamp(lines().length), level: "info", message: `$ ${value}` }])}
      />
    </View>
  );
}
