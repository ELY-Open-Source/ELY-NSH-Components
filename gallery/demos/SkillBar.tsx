import { View } from "nsh";
import { SkillBar } from "ely/game";
import { sample } from "../samples/game";

/** 2081 SkillBar: the skills on number keys: each key with its skill, the key to press, and the ones cooling down dimmed with seconds left. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkillBar skills={sample.skills} cooldowns={[0, 6, 0, 22]} />
      <SkillBar skills={sample.skills} cooldowns={[3, 0, 0, 0]} variant="solid" />
    </View>
  );
}
