import { View } from "nsh";
import { SampleInspector } from "ely/ai";
import { sample } from "../samples/ai";

/** 2592 SampleInspector: one eval sample: keys to page through the samples, a pass or fail tag, the input, the expected answer and the model's answer, and a key to flag it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SampleInspector inputs={sample.si_inputs} expected={sample.si_expected} outputs={sample.si_outputs} passed={[0, 2]} />
      <SampleInspector inputs={sample.si_inputs} expected={sample.si_expected} outputs={sample.si_outputs} passed={[0, 2]} variant="cells" />
    </View>
  );
}
