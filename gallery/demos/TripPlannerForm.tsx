import { View } from "nsh";
import { TripPlannerForm } from "ely/travel";
import { sample } from "../samples/travel";

/** 1766 TripPlannerForm: planning a trip: from and to with a key to swap them, leave now, depart at or arrive by, the time, the modes to use, and a key to plan. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripPlannerForm from={sample.plan_from} to={sample.plan_to} time={sample.plan_time} modes={sample.plan_modes} />
      <TripPlannerForm from={sample.plan_from} to={sample.plan_to} time={sample.plan_time} modes={sample.plan_modes} variant="bare" />
    </View>
  );
}
