import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1945 MuteOptions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1945" } });
  await measure(app, "1945 MuteOptions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1945 MUTEOPTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
