import { View } from "nsh";
import { TravelNoticeForm } from "ely/banking";

/** 0529 TravelNoticeForm: telling the bank about a trip: the countries as tags, the dates as a range and a phone to reach while away. */
export function Demo() {
  return (
    <View class="gap-6">
      <TravelNoticeForm />
      <TravelNoticeForm variant="bare" size="small" />
    </View>
  );
}
