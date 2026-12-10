import { View } from "nsh";
import { WidgetComplication } from "ely/home";

/** 1535 WidgetComplication: a small home widget for a watch face or home screen: a title, one reading on a segment display, and a status dot. */
export function Demo() {
  return (
    <View class="gap-6">
      <WidgetComplication title="Indoor" value="21.5" unit="°C" />
      <WidgetComplication title="Solar" value="3.2" unit="kW" variant="ink" />
    </View>
  );
}
