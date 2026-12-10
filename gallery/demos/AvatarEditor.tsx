import { View } from "nsh";
import { AvatarEditor } from "ely/social";
import { sample } from "../samples/social";

/** 1890 AvatarEditor: where a profile photo is set: the crop frame over the picture, the avatar it makes in both shapes, and choose, remove and save keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <AvatarEditor src={sample.avatar} name={sample.people[0]} />
      <AvatarEditor src={sample.avatar} name={sample.people[0]} variant="plain" />
    </View>
  );
}
