import { View } from "nsh";
import { ItemAnalysis } from "ely/education";
import { sample } from "../samples/education";

/** 1042 ItemAnalysis: how each test question behaved: each question placed by difficulty and discrimination, a table with both figures and a flag for questions to review, and the question chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ItemAnalysis rows={sample.item_rows} points={sample.item_points} />
      <ItemAnalysis rows={sample.item_rows} points={sample.item_points} variant="bubble" />
    </View>
  );
}
