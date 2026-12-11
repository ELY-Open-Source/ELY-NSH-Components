import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0025 TagInput: adds and removes chips", async () => {
  const app = await open("../App.tsx", { storage: { page: "0025" } });
  await app.press("0025 TAGINPUT");
  await measure(app, "0025 TagInput chips", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:+ ADD TAG >> nth=0");
      await app.type("label:MODULE TAGS >> nth=0", `BUS${i}\n`);
      await app.press(`label:REMOVE BUS${i}`);
      await app.wait(100);
    }
  });
}, 60_000);
