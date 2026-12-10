import { View } from "nsh";
import { TaktBoard } from "ely/industry";

/** 2228 TaktBoard: the takt board over the line: seconds left in this takt on big segments, the takt used as a bar, and plan against actual so far. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaktBoard takt={58} elapsed={31} plan={124} actual={121} />
      <TaktBoard takt={72} elapsed={66} plan={88} actual={91} variant="lcd" />
    </View>
  );
}
