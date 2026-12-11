import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1111 UsageMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1111" } });
  await measure(app, "1111 UsageMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1111 USAGEMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
