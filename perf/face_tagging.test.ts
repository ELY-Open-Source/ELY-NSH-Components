import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1431 FaceTagging: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1431" } });
  await measure(app, "1431 FaceTagging mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1431 FACETAGGING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
