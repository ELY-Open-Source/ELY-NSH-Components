import { View } from "nsh";
import { ExposureLimitBar } from "ely/finance";
import { sample } from "../samples/finance";

/** 0439 ExposureLimitBar: each limit as a cell bar filling toward its cap, the lamp lighting where usage crosses the warning line. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExposureLimitBar limits={sample.limits} usage={[0.62, 0.88, 0.41, 0.97]} warning={0.85} />
      <ExposureLimitBar limits={sample.limits} usage={[0.62, 0.88, 0.41, 0.97]} warning={0.85} variant="scan" size="small" />
    </View>
  );
}
