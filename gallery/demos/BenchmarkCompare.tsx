import { View } from "nsh";
import { BenchmarkCompare } from "ely/finance";
import { sample } from "../samples/finance";

/** 0409 BenchmarkCompare: the portfolio's return against a chosen benchmark on one chart, the excess return and tracking figures in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <BenchmarkCompare portfolio={[0, 2.1, 1.4, 4.8, 6.2, 5.1, 8.7, 11.3]} benchmarks={[[0, 1.6, 1.9, 3.2, 4.4, 4.0, 6.1, 7.9], [0, 0.4, 0.9, 1.1, 1.8, 2.0, 2.6, 3.1]]} names={sample.benchmarks} ticks={sample.equity_ticks} />
      <BenchmarkCompare portfolio={[0, 2.1, 1.4, 4.8, 6.2, 5.1, 8.7, 11.3]} benchmarks={[[0, 1.6, 1.9, 3.2, 4.4, 4.0, 6.1, 7.9], [0, 0.4, 0.9, 1.1, 1.8, 2.0, 2.6, 3.1]]} names={sample.benchmarks} ticks={sample.equity_ticks} value={1} variant="area" />
    </View>
  );
}
