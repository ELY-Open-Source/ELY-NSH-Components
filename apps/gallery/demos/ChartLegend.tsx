import { signal, View } from "nsh";
import { ChartLegend } from "ely-nsh";

const series = ["Drums", "Bass", "Lead"];

export default function ChartLegendDemo() {
  const hidden = signal<number[]>([]);
  return (
    <View>
      <ChartLegend
        label="Channel legend"
        series={series}
        hidden={hidden()}
        onToggle={({ index, shown }) => hidden.set(shown ? hidden().filter((i) => i !== index) : [...hidden(), index])}
      />
    </View>
  );
}
