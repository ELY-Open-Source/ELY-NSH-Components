import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0951 TeachingWhiteboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0951" } });
  await measure(app, "0951 TeachingWhiteboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0951 TEACHINGWHITEBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
