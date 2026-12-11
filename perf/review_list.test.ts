import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0600 ReviewList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0600" } });
  await measure(app, "0600 ReviewList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0600 REVIEWLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
