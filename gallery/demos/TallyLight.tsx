import { View } from "nsh";
import { TallyLight } from "ely/video";

/** 1499 TallyLight: a camera's tally: the program and preview lamps and the camera number. */
export function Demo() {
  return (
    <View class="gap-6">
      <TallyLight camera={1} state={2} />
      <TallyLight camera={3} state={1} variant="lcd" />
    </View>
  );
}
