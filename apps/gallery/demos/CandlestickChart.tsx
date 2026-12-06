import { View } from "nsh";
import { CandlestickChart } from "ely-nsh";

const candles = [
  { date: "Mon", open: 24, high: 27, low: 23, close: 26 },
  { date: "Tue", open: 26, high: 28, low: 24, close: 25 },
  { date: "Wed", open: 25, high: 29, low: 25, close: 28 },
  { date: "Thu", open: 28, high: 31, low: 27, close: 30 },
  { date: "Fri", open: 30, high: 30, low: 26, close: 27 },
  { date: "Sat", open: 27, high: 29, low: 26, close: 29 },
];

export default function CandlestickChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <CandlestickChart label="Sample pack price" candles={candles} />
    </View>
  );
}
