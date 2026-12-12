import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0108 Panel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0108" } });
  await measure(app, "0108 Panel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
