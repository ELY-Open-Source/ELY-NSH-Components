import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2539 CodeOutputBlock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2539" } });
  await measure(app, "2539 CodeOutputBlock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2539 CODEOUTPUTBLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
