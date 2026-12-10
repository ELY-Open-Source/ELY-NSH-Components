import { View } from "nsh";
import { WidgetGrid } from "ely/saas";
import { sample } from "../samples/saas";

/** 1074 WidgetGrid: a dashboard's widgets in a grid, each a panel with its figure and trace; an edit key turns on remove keys on every panel. */
export function Demo() {
  return (
    <View class="gap-6">
      <WidgetGrid titles={sample.metrics} readings={sample.metric_values} values={sample.widget_values} />
      <WidgetGrid titles={sample.metrics} readings={sample.metric_values} values={sample.widget_values} variant="inset" />
    </View>
  );
}
