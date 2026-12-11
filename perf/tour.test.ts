import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0195 Tour: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0195" } });
  await measure(app, "0195 Tour mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0195 TOUR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
