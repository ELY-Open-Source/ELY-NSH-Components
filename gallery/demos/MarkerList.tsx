import { View } from "nsh";
import { MarkerList } from "ely/video";
import { sample } from "../samples/video";

/** 1398 MarkerList: the edit's markers as a table of timecode, name and note, with the color for a new marker. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarkerList markers={sample.edit_markers} />
      <MarkerList markers={sample.edit_markers} variant="striped" />
    </View>
  );
}
