import { View } from "nsh";
import { Heatmap } from "ely-nsh";

const rows = ["Mon", "Tue", "Wed", "Thu", "Fri"];
const columns = ["10", "12", "14", "16", "18", "20"];
const values = [
  1, 3, 4, 2, 5, 6,
  0, 2, 5, 4, 6, 7,
  2, 3, 3, 5, 7, 8,
  1, 4, 6, 6, 8, 8,
  3, 5, 7, 8, 8, 6,
];

export default function HeatmapDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <Heatmap label="Bookings by hour" rows={rows} columns={columns} values={values} />
    </View>
  );
}
