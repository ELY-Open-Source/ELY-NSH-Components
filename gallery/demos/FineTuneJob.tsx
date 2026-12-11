import { View } from "nsh";
import { FineTuneJob } from "ely/ai";
import { sample } from "../samples/ai";

/** 2596 FineTuneJob: a fine-tuning job: its stage from queued to done, how far training is, the training and validation loss by step, and a key to cancel it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FineTuneJob stage={2} progress={62} steps={sample.ft_steps} train={[2.1, 1.6, 1.2, 0.98, 0.85, 0.79]} valid={[2.2, 1.7, 1.35, 1.12, 1.04, 1.01]} />
      <FineTuneJob stage={3} progress={100} steps={sample.ft_steps} train={[2.1, 1.6, 1.2, 0.98, 0.85, 0.79]} valid={[2.2, 1.7, 1.35, 1.12, 1.04, 1.01]} variant="area" />
    </View>
  );
}
