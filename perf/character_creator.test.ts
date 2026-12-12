import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2120 CharacterCreator: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2120" } });
  await measure(app, "2120 CharacterCreator theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
