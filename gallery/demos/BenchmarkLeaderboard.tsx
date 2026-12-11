import { View } from "nsh";
import { BenchmarkLeaderboard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2602 BenchmarkLeaderboard: a benchmark leaderboard: the benchmark to rank by, the top models' scores as bars, and every model ranked with its score. */
export function Demo() {
  return (
    <View class="gap-6">
      <BenchmarkLeaderboard benchmarks={sample.bench_names} models={sample.bench_models} scores={[[81, 60, 72], [74, 88, 70], [69, 71, 90], [77, 65, 61], [58, 54, 66]]} />
      <BenchmarkLeaderboard benchmarks={sample.bench_names} models={sample.bench_models} scores={[[81, 60, 72], [74, 88, 70], [69, 71, 90], [77, 65, 61], [58, 54, 66]]} variant="open" />
    </View>
  );
}
