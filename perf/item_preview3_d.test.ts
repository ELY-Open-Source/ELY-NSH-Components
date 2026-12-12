import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2159 ItemPreview3D: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2159" } });
  await measure(app, "2159 ItemPreview3D theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
