import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2108 PhotoMode: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2108" } });
  await measure(app, "2108 PhotoMode theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
