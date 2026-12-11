import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1087 TeamList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1087" } });
  await measure(app, "1087 TeamList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1087 TEAMLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
