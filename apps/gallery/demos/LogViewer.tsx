import { View } from "nsh";
import { LogViewer, type LogLevel } from "ely-nsh";

const messages: [LogLevel, string][] = [
  ["info", "Bounce started"],
  ["info", "Audio device opened at 48 kHz"],
  ["info", "Rendering 12 tracks"],
  ["debug", "Reverb tail extended to 2.4 s"],
  ["warn", "Clipping on channel 3, limiter on"],
  ["warn", "Dropout recovered after 2 ms"],
  ["info", "Encoding WAV 24 bit"],
  ["info", "Bounce finished in 4.2 s"],
];
const lines = messages.map(([level, message], i) => ({ time: `00:0${i}.${(i * 37) % 10}`, level, message }));

export default function LogViewerDemo() {
  return (
    <View class="w-full max-w-[720px]" style={{ height: 320 }}>
      <LogViewer label="Render log" lines={lines} />
    </View>
  );
}
