import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2125 MapScreen: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2125" } });
  await measure(app, "2125 MapScreen theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
