import { View } from "nsh";
import { MoodCheckIn } from "ely/medical";
import { sample } from "../samples/medical";

/** 0923 MoodCheckIn: a daily mood check-in: how today feels on a scale, energy on a slider, what is behind it as chips, the past week's moods as a trace, and a key to save. */
export function Demo() {
  return (
    <View class="gap-6">
      <MoodCheckIn week={sample.mood_week} factors={sample.mood_factors} />
      <MoodCheckIn week={sample.mood_week} factors={sample.mood_factors} variant="steps" />
    </View>
  );
}
