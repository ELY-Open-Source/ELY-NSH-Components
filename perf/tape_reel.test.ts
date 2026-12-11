import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0352 TapeReel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0352" } });
  await measure(app, "0352 TapeReel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0352 TAPEREEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
