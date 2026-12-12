import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0990 Gradebook: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0990" } });
  await measure(app, "0990 Gradebook theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
