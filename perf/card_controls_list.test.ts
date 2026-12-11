import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0519 CardControlsList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0519" } });
  await measure(app, "0519 CardControlsList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0519 CARDCONTROLSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
