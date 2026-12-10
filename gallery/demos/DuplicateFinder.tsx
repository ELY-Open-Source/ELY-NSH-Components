import { View } from "nsh";
import { DuplicateFinder } from "ely/video";
import { sample } from "../samples/video";

/** 1437 DuplicateFinder: clips found twice: each group of copies in an outline with size and place, and keys to keep the newest or remove the rest. */
export function Demo() {
  return (
    <View class="gap-6">
      <DuplicateFinder rows={sample.duplicate_rows} depths={sample.duplicate_depths} />
      <DuplicateFinder rows={sample.duplicate_rows} depths={sample.duplicate_depths} variant="outline" />
    </View>
  );
}
