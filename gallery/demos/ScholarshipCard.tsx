import { View } from "nsh";
import { ScholarshipCard } from "ely/education";
import { sample } from "../samples/education";

/** 1011 ScholarshipCard: one scholarship to apply for: its name and sponsor, the award in large figures, who can apply, the time left to the deadline, and a key to apply. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScholarshipCard name={sample.scholarships[0]} sponsor={sample.sponsors[0]} amount={5000} currency="USD" rules={sample.scholarship_rules} deadline={Date.now() + 1209600000} />
      <ScholarshipCard name={sample.scholarships[1]} sponsor={sample.sponsors[1]} amount={1200} currency="USD" rules={sample.scholarship_rules} deadline={Date.now() + 259200000} variant="ink" />
    </View>
  );
}
