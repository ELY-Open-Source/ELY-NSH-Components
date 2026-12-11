import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1486 SourceList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1486" } });
  await measure(app, "1486 SourceList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1486 SOURCELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
