import { View } from "nsh";
import { CourierTaskList } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0779 CourierTaskList: a courier's deliveries for the day as rows that swipe to pin, report or drop, with how many are left on a badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourierTaskList titles={sample.courier_titles} details={sample.courier_details} />
      <CourierTaskList titles={sample.courier_titles} details={sample.courier_details} variant="plates" />
    </View>
  );
}
