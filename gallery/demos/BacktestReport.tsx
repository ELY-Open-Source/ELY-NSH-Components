import { View } from "nsh";
import { BacktestReport } from "ely/finance";
import { sample } from "../samples/finance";

/** 0431 BacktestReport: a strategy's backtest: headline statistics in a strip, equity against the benchmark and the monthly returns on a heat grid. */
export function Demo() {
  return (
    <View class="gap-6">
      <BacktestReport stats={sample.backtest_stats} equity={[[100, 108, 104, 117, 126, 121, 139, 151], [100, 104, 103, 109, 114, 112, 120, 126]]} ticks={sample.backtest_ticks} years={sample.backtest_years} monthly={[[2.1, -1.2, 3.4, 0.8, -0.4, 1.9, 2.2, -2.8, 1.1, 3.0, 0.6, 1.4], [-0.9, 1.8, 2.6, -1.4, 0.3, 2.4, 1.0, 0.7, -1.9, 2.2, 1.5, 0.9]]} />
      <BacktestReport stats={sample.backtest_stats} equity={[[100, 108, 104, 117, 126, 121, 139, 151], [100, 104, 103, 109, 114, 112, 120, 126]]} ticks={sample.backtest_ticks} years={sample.backtest_years} monthly={[[2.1, -1.2, 3.4, 0.8, -0.4, 1.9, 2.2, -2.8, 1.1, 3.0, 0.6, 1.4]]} variant="ink" />
    </View>
  );
}
