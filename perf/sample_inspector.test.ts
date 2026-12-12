import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2592 SampleInspector: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2592" } });
  await measure(app, "2592 SampleInspector theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
