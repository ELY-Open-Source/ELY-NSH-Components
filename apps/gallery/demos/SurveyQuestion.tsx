import { signal, View } from "nsh";
import { SurveyQuestion } from "ely-nsh";

export default function SurveyQuestionDemo() {
  const v = signal(["Good"]);
  return (
    <View class="w-full max-w-[560px]">
      <SurveyQuestion question="How did the take feel?" variant="scale" options={["Rough", "Fair", "Good", "Great"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
