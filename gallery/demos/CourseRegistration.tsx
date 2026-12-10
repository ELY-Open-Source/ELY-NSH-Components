import { View } from "nsh";
import { CourseRegistration } from "ely/education";
import { sample } from "../samples/education";

/** 1012 CourseRegistration: picking next term's courses: the sections to tick with their times and seats left, the credits picked against the cap on a lamp bar, a warning when times clash, and a key to register. */
export function Demo() {
  return (
    <View class="gap-6">
      <CourseRegistration sections={sample.reg_sections} times={sample.reg_times} credits={[4, 3, 4, 3, 2]} slots={[1, 2, 1, 3, 4]} cap={16} />
      <CourseRegistration sections={sample.reg_sections} times={sample.reg_times} credits={[4, 3, 4, 3, 2]} slots={[1, 2, 1, 3, 4]} cap={16} variant="card" />
    </View>
  );
}
