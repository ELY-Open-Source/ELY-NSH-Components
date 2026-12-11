import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0930 FallDetectionAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0930" } });
  await measure(app, "0930 FallDetectionAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0930 FALLDETECTIONALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
