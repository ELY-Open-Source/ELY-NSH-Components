import { View } from "nsh";
import { RunSummaryCard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2561 RunSummaryCard: a finished run: its title and outcome, the steps, tool calls, tokens, cost and time, a summary, and a key to open the full log. */
export function Demo() {
  return (
    <View class="gap-6">
      <RunSummaryCard title={sample.run_name} outcome={sample.run_outcome} figures={sample.run_figures} summary={sample.run_summary} />
      <RunSummaryCard title={sample.run_name} outcome={sample.run_outcome} figures={sample.run_figures} summary={sample.run_summary} variant="ink" />
    </View>
  );
}
