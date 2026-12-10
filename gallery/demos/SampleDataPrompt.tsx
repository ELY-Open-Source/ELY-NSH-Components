import { View } from "nsh";
import { SampleDataPrompt } from "ely/saas";
import { sample } from "../samples/saas";

/** 1061 SampleDataPrompt: an empty account offered sample data: a plate saying why, the sample sets to choose with what each holds, and keys to load one or start blank. */
export function Demo() {
  return (
    <View class="gap-6">
      <SampleDataPrompt sets={sample.sample_sets} hints={sample.sample_hints} loading={false} />
      <SampleDataPrompt sets={sample.sample_sets} hints={sample.sample_hints} loading={false} variant="inline" />
    </View>
  );
}
