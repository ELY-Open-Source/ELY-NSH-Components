import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2481 SpeedCamera: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2481" } });
  await measure(app, "2481 SpeedCamera theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
