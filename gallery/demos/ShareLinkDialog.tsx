import { signal, View } from "nsh";
import { Button } from "ely/ui";
import { ShareLinkDialog } from "ely/video";
import { sample } from "../samples/video";

/** 1470 ShareLinkDialog: sharing a review link: where to send it and who may do what, a switch to allow downloads, and a password. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <ShareLinkDialog link="https://review.example/harbour-v3" checked />
      <Button label={sample.share_open} onPress={() => open.set(true)} />
      <ShareLinkDialog open={open()} link="https://review.example/teaser-v7" variant="sheet" onClose={() => open.set(false)} />
    </View>
  );
}
