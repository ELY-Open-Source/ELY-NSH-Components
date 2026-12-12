import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0160 JsonViewer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0160" } });
  await measure(app, "0160 JsonViewer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
