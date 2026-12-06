import { View } from "nsh";
import { GanttChart } from "ely-nsh";

const tasks = [
  ["Write songs", 1, 9],
  ["Record drums", 8, 13],
  ["Record vocals", 12, 18],
  ["Mix", 17, 24],
  ["Master", 24, 27],
].map(([name, start, end]) => ({ name: name as string, start: start as number, end: end as number }));

export default function GanttChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <GanttChart label="Album schedule" tasks={tasks} days={28} today={10} />
    </View>
  );
}
