import { View } from "nsh";
import { AppointmentWindow } from "ely/logistics";

/** 0776 AppointmentWindow: booking a delivery appointment: the day on a calendar, from and to times inside the site's hours, a window outside them refused, confirmed with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <AppointmentWindow opens="06:00" closes="18:00" />
      <AppointmentWindow opens="07:00" closes="15:00" variant="plain" />
    </View>
  );
}
