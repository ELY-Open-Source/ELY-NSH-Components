import { View } from "nsh";
import { AssignmentCard } from "ely/education";
import { sample } from "../samples/education";

/** 0969 AssignmentCard: one piece of homework: its title and course, the brief, points and kind as facts, its state on a tag, the time left to the deadline, and a key to open it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AssignmentCard title={sample.assignments[0]} course={sample.courses[0]} brief={sample.assignment_briefs[0]} facts={sample.assignment_facts} state={sample.assignment_states[1]} due={Date.now() + 172800000} />
      <AssignmentCard title={sample.assignments[1]} course={sample.courses[1]} brief={sample.assignment_briefs[1]} facts={sample.assignment_facts} state={sample.assignment_states[0]} due={Date.now() + 3600000} variant="rail" />
    </View>
  );
}
