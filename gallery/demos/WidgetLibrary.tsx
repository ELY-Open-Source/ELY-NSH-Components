import { View } from "nsh";
import { WidgetLibrary } from "ely/saas";
import { sample } from "../samples/saas";

/** 1075 WidgetLibrary: the widgets that can be added to a dashboard: views by kind with how many of each, and a list of widgets with what each shows; choosing one adds it. */
export function Demo() {
  return (
    <View class="gap-6">
      <WidgetLibrary names={sample.widgets} descriptions={sample.widget_details} kinds={sample.widget_kinds} />
      <WidgetLibrary names={sample.widgets} descriptions={sample.widget_details} kinds={sample.widget_kinds} variant="index" />
    </View>
  );
}
