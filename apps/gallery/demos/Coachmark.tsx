import { View } from "nsh";
import { Coachmark, Text as Body } from "ely-nsh";

export default function CoachmarkDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Coachmark trigger="Record">
        <Body text="Press to record a new take on the armed track." />
      </Coachmark>
    </View>
  );
}
