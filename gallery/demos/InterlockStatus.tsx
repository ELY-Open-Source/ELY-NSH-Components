import { View } from "nsh";
import { InterlockStatus } from "ely/industry";
import { sample } from "../samples/industry";

/** 2201 InterlockStatus: an interlock's permissives: how many conditions are met, and each condition with a lamp lit while it holds. */
export function Demo() {
  return (
    <View class="gap-6">
      <InterlockStatus name="Press start permit" conditions={sample.permits} met={[0, 1, 2, 4]} />
      <InterlockStatus name="Kiln burner permit" conditions={sample.permits} met={[0, 1, 2, 3, 4]} variant="ink" />
    </View>
  );
}
