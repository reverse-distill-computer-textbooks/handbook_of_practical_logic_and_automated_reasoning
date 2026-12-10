(* Finite ground congruence closure; no inequalities or quantifiers. *)
let terms = [|
  "north", []; "south", [];
  "normalize", [0]; "normalize", [1];
  "pair", [2; 0]; "pair", [3; 1];
  "archive", [2]; "archive", [3]; "archive", []
|]

let close ts equations =
  let n = Array.length ts in
  Array.iteri (fun i (_, args) ->
    if List.exists (fun j -> j < 0 || j >= i) args then
      invalid_arg "arguments must refer to earlier terms") ts;
  let p = Array.init n Fun.id in
  let rec root x =
    if p.(x) = x then x else (
      let r = root p.(x) in
      p.(x) <- r; r)
  in
  let merge a b =
    let x = root a and y = root b in
    if x = y then false else (p.(max x y) <- min x y; true)
  in
  List.iter (fun (a,b) ->
    if a < 0 || b < 0 || a >= n || b >= n then invalid_arg "equation index";
    ignore (merge a b)) equations;
  let rec saturate () =
    let seen = Hashtbl.create n and changed = ref false in
    Array.iteri (fun i (symbol,args) ->
      let key = symbol, List.map root args in
      match Hashtbl.find_opt seen key with
      | None -> Hashtbl.add seen key i
      | Some j -> if merge i j then changed := true) ts;
    if !changed then saturate ()
  in
  saturate ();
  Array.init n root

let () =
  let candidates = [0,1; 2,3; 4,5; 6,7] in
  for mask = 0 to 15 do
    let eq = List.filter_map (fun (i,pair) ->
      if mask land (1 lsl i) = 0 then None else Some pair)
      (List.mapi (fun i pair -> i,pair) candidates) in
    let p = close terms eq in
    assert ((p.(0) = p.(1)) = (mask land 1 <> 0));
    assert ((p.(2) = p.(3)) = (mask land 3 <> 0));
    assert ((p.(4) = p.(5)) = (mask land 5 <> 0));
    assert ((p.(6) = p.(7)) = (mask land 11 <> 0));
    assert (p.(6) <> p.(8))
  done;
  let ts = [|"x", []; "y", []; "a", []; "b", [];
              "early", [2]; "early", [3]; "late", [0]; "late", [1]|] in
  let p = close ts [2,6; 3,7; 0,1] in
  assert (p.(4) = p.(5));
  let p = close terms [0,1] in
  Printf.printf "pair outputs equal: %b\n" (p.(4) = p.(5));
  let p = close terms [2,3] in
  Printf.printf "equal outputs imply equal inputs: %b\n" (p.(0) = p.(1))
