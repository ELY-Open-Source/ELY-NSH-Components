import { View } from "nsh";
import { RazorTool } from "ely/video";
import { sample } from "../samples/video";

/** 1394 RazorTool: the razor: a key to arm it with its shortcut, the count of cuts, and the clip's wave with the cut marks to move. */
export function Demo() {
  return (
    <View class="gap-6">
      <RazorTool peaks={sample.dialog_peaks} cuts={[0.2, 0.45, 0.8]} duration={24} pressed />
      <RazorTool peaks={sample.dialog_peaks} cuts={[0.5]} duration={24} variant="ink" />
    </View>
  );
}
