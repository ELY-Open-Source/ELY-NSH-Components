import { View } from "nsh";
import { LineFlowMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2305 LineFlowMap: power flows: the flows between buses as bands, a lamp once a line runs past its limit, and each line's flow and loading. */
export function Demo() {
  return (
    <View class="gap-6">
      <LineFlowMap buses={sample.buses} flows={sample.line_flows} limits={[600, 400, 350, 500]} />
      <LineFlowMap buses={sample.buses} flows={sample.line_flows} limits={[600, 300, 350, 500]} variant="ruled" />
    </View>
  );
}
