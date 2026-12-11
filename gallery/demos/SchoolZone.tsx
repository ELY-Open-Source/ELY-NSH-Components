import { View } from "nsh";
import { SchoolZone } from "ely/gov";

/** 2488 SchoolZone: a school zone: the zone limit in digits, a lamp while the limit is in force, the hours it applies, and average speeds through the day. */
export function Demo() {
  return (
    <View class="gap-6">
      <SchoolZone school="Elm Primary" limit="30" live={true} hours={["07:30-09:00", "14:30-16:00"]} speeds={[31, 28, 26, 38, 42, 29, 27]} />
      <SchoolZone school="Hill Secondary" limit="20" live={false} hours={["08:00-09:00", "15:00-16:30"]} speeds={[35, 33, 30, 44, 47, 36, 32]} variant="lcd" />
    </View>
  );
}
