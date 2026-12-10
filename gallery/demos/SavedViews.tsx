import { View } from "nsh";
import { SavedViews } from "ely/saas";
import { sample } from "../samples/saas";

/** 1076 SavedViews: named filters kept for later: the saved views to switch between, each with its owner, and a name field to save what is on screen as another. */
export function Demo() {
  return (
    <View class="gap-6">
      <SavedViews names={sample.views} owners={sample.view_owners} current={0} />
      <SavedViews names={sample.views} owners={sample.view_owners} current={1} variant="quiet" />
    </View>
  );
}
