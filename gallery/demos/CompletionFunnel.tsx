import { View } from "nsh";
import { CompletionFunnel } from "ely/education";
import { sample } from "../samples/education";

/** 1033 CompletionFunnel: how far learners get through a course: enrolled, started, halfway, finished and certified as a funnel, the completion rate, and where learners left, module by module. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompletionFunnel stages={sample.funnel_stages} counts={[1200, 980, 610, 402, 355]} modules={sample.modules} left={[220, 180, 120, 60]} />
      <CompletionFunnel stages={sample.funnel_stages} counts={[1200, 980, 610, 402, 355]} modules={sample.modules} left={[220, 180, 120, 60]} variant="steps" />
    </View>
  );
}
