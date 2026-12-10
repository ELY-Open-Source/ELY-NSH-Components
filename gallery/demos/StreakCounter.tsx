import { View } from "nsh";
import { StreakCounter } from "ely/education";

/** 1028 StreakCounter: days in a row of study: the streak in counter cells, a lamp for each day this week, the best streak so far, the freezes left, and a key that spends one to save the streak. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreakCounter days={12} best={30} week={[0, 1, 2, 3]} freezes={2} />
      <StreakCounter days={0} best={30} week={[]} freezes={0} variant="ink" />
    </View>
  );
}
