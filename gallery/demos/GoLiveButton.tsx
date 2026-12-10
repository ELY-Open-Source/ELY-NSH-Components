import { View } from "nsh";
import { GoLiveButton } from "ely/video";

/** 1482 GoLiveButton: the key to go live, held to the end so it is not hit by chance; while live it turns into a held key to end the stream, with the live tag. */
export function Demo() {
  return (
    <View class="gap-6">
      <GoLiveButton />
      <GoLiveButton live variant="ink" />
    </View>
  );
}
