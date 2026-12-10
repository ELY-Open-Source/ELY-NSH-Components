import { View } from "nsh";
import { PipeFlow } from "ely/industry";

/** 2187 PipeFlow: flow in a pipe: the line's name and rate, the recent rate as a trace, and the direction of flow to set. */
export function Demo() {
  return (
    <View class="gap-6">
      <PipeFlow name="L-12 Feed" rate={18.4} history={[16.2, 16.8, 17.5, 18.1, 17.9, 18.4]} unit="m³/h" />
      <PipeFlow name="L-30 Return" rate={4.2} history={[5.1, 4.8, 4.6, 4.4, 4.2]} unit="m³/h" direction={1} variant="bars" />
    </View>
  );
}
