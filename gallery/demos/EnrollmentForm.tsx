import { View } from "nsh";
import { EnrollmentForm } from "ely/education";
import { sample } from "../samples/education";

/** 1008 EnrollmentForm: enrolling a new student in four steps: the student's details, the guardian's, the programme and start date, then a review with a consent tick before it is sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnrollmentForm programmes={sample.programmes} />
      <EnrollmentForm programmes={sample.programmes} variant="numbered" />
    </View>
  );
}
