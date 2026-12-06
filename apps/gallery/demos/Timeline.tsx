import { View } from "nsh";
import { Timeline } from "ely-nsh";

const entries = [
  ["09:12", "Session created"],
  ["09:40", "Kick take 3 recorded"],
  ["10:05", "Snare muted"],
  ["10:31", "Bass gain set to -4 dB"],
  ["11:02", "Mix bounced"],
].map(([time, title]) => ({ time, title }));

export default function TimelineDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <Timeline label="Session history" entries={entries} />
    </View>
  );
}
