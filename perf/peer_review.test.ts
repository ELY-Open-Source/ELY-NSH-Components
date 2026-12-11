import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0965 PeerReview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0965" } });
  await measure(app, "0965 PeerReview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0965 PEERREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
