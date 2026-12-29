#[derive(Clone)]
pub struct BindingState {
    pub defined: bool,
    pub loop_def: bool,
    pub loop_invalid: bool,
    pub loop_multi: bool, // identifies if loop runs define more than once
    pub multi_def: bool,
    pub maybe_def: bool,
    pub valid: bool,
    pub maybe_valid: bool,
    pub is_used: bool,
    pub lock_ln: u64,
    pub locked: bool,
    pub hit_break: bool,
    pub slice_of: String,
}

pub fn new_binding_state() -> BindingState {
    return BindingState {
        defined: false,
        loop_def: false,
        loop_invalid: false,
        loop_multi: false,
        multi_def: false,
        maybe_def: false,
        hit_break: false,
        valid: false,
        maybe_valid: false,
        is_used: false,
        lock_ln: 0,
        locked: false,
        slice_of: "".to_string(),
    };
}

pub struct Event {
    srcfile: String,
    ln_no: u64,
    ev_type: String,
}

pub fn new_event(esrcfile: &str, eln_no: u64, etype: &str) -> Event {
    //
    return Event {
        srcfile: esrcfile.to_string(),
        ln_no: eln_no,
        ev_type: etype.to_string(),
    };
}

impl Event {
    fn PrintEvent(&self, n_indent: u64) {
        let mut indent: String = "".to_string();
        let mut indent_ctr: u64 = 0;

        while indent_ctr < n_indent {
            indent = format!("{}    ", indent);
            indent_ctr += 1;
        }

        println!(
            "    * {}:{} -- {}{}",
            self.srcfile, self.ln_no, indent, self.ev_type
        );
    }
}

fn get_level_event_indices(
    hist: &Vec<Event>,
    start: usize,
    stop: usize,
    debug: bool,
    open_tail: &mut bool,
) -> Vec<usize> {
    let mut ind: usize = start;
    let mut levels: Vec<String> = vec![];
    let mut indices: Vec<usize> = vec![];
    let mut final_type: String = "".to_string();
    let mut handled: bool;
    let mut breakout: bool;

    *open_tail = false;

    while ind <= stop {
        if ind >= hist.len() {
            break;
        }
        let event: &Event = &hist[ind];

        //--------------------------------------------------------------------//
        // First: check for events which can pop-off levels                   //
        //--------------------------------------------------------------------//
        breakout = false;
        handled = true;
        match &event.ev_type[..] {
            "elif" => {
                loop {
                    if levels.len() == 0 {
                        breakout = true;
                        break;
                    }

                    let popped: String = levels.pop().expect("shouldwork");
                    match &popped[..] {
                        "if" | "elif" => {
                            break;
                        }
                        _ => {}
                    }
                }
                // levels.push("elif".to_string());
            }
            "else" => {
                loop {
                    if levels.len() == 0 {
                        breakout = true;
                        break;
                    }

                    let popped: String = levels.pop().expect("shouldwork");
                    match &popped[..] {
                        "if" | "elif" => {
                            break;
                        }
                        _ => {}
                    }
                }
                // levels.push("else".to_string());
            }
            "endif" => loop {
                if levels.len() == 0 {
                    breakout = true;
                    break;
                }
                let popped: String = levels.pop().expect("shouldwork");
                match &popped[..] {
                    "if" | "elif" | "else" => {
                        break;
                    }
                    _ => {}
                }
            },
            "endloop" => {
                // println!("ENDLOOP levels = {:?}", levels);
                loop {
                    if levels.len() == 0 {
                        breakout = true;
                        break;
                    }
                    let popped: String = levels.pop().expect("shouldwork");
                    if popped == "loop" || popped.starts_with("loop:") {
                        break;
                    }
                    if popped == "forloop" || popped.starts_with("forloop:") {
                        break;
                    }
                    if popped == "whileloop" || popped.starts_with("whileloop:") {
                        break;
                    }
                }
            }
            "endfn" => {
                // println!("ENDFN levels_0 = {:?}", levels);
                loop {
                    if levels.len() == 0 {
                        breakout = true;
                        break;
                    }
                    let popped: String = levels.pop().expect("shouldwork");
                    if popped == "fn" {
                        break;
                    }
                }
                // println!("ENDFN levels_F = {:?}", levels);
            }
            _ => {
                handled = false;
            }
        }

        if breakout {
            // if debug {
            //     println!("    # {} // {},{}", event.ev_type, levels.len(), ind);
            //     println!("      ^^^ BREAKING OUT!!!");
            // }
            break;
        } else {
            if debug {
                println!("    # {} // {},{}", event.ev_type, levels.len(), ind);
            }
        }

        if levels.len() == 0 {
            final_type = event.ev_type.clone();

            indices.push(ind);
            if debug {
                println!("      ^^^ PUSHING INDEX...");
            }
        }

        //--------------------------------------------------------------------//
        // Finally: check for events which can push-on new levels             //
        //--------------------------------------------------------------------//
        match &event.ev_type[..] {
            "decl" | "decl/def" | "def" => {}
            "invalid" => {}
            "unlock" => {}
            "use" => {}
            "break" => {}
            "fn" => {
                levels.push("fn".to_string());
            }
            "if" => {
                levels.push("if".to_string());
            }
            "elif" => {
                levels.push("elif".to_string());
            }
            "else" => {
                levels.push("else".to_string());
            }
            "forloop" => {
                levels.push("forloop".to_string());
            }
            "loop" => {
                levels.push("loop".to_string());
            }
            "whileloop" => {
                levels.push("whileloop".to_string());
            }
            _ => {
                if event.ev_type.starts_with("sliceof ") {
                    // sliceof sliceable
                } else if event.ev_type.starts_with("locked:") {
                    // lock placed on a binding
                } else if is_loop_label_event(&event.ev_type) {
                    levels.push(event.ev_type.clone());
                } else if event.ev_type.starts_with("break:") {
                } else if !handled {
                    println!("Unhandled: {}", event.ev_type);
                }
            }
        }

        ind += 1;
    }

    match &final_type[..] {
        "if" | "elif" | "else" => {
            //----------------------------------------------------------------//
            // Keep the index and flag it: the caller will evaluate the       //
            // block's body as the current execution path (everything in the  //
            // history before the use-site definitely executed).              //
            //----------------------------------------------------------------//
            *open_tail = true;
        }
        _ => {}
    }

    if debug {
        println!("indices = {:?}", indices);
        println!("");
    }

    return indices;
}

fn is_loop_label_event(ev_type: &str) -> bool {
    return ev_type.starts_with("loop:")
        || ev_type.starts_with("forloop:")
        || ev_type.starts_with("whileloop:");
}

fn event_in_loop(levels: &Vec<String>) -> bool {
    for level in levels {
        if level == "loop" {
            return true;
        } else if level.starts_with("loop:") {
            return true;
        }

        if level == "forloop" {
            return true;
        } else if level.starts_with("forloop:") {
            return true;
        }

        if level == "whileloop" {
            return true;
        } else if level.starts_with("whileloop:") {
            return true;
        }
    }
    return false;
}

fn get_final_level(levels: &Vec<String>) -> String {
    let n_levels = levels.len();
    if n_levels > 0 {
        return levels[n_levels - 1].clone();
    }

    return "".to_string();
}

fn get_final_loop_type(levels: &Vec<String>) -> String {
    let mut final_loop_type: String = "".to_string();

    for level in levels {
        if level == "loop" {
            final_loop_type = level.clone();
        } else if level.starts_with("loop:") {
            final_loop_type = level.clone();
        }

        if level == "forloop" {
            final_loop_type = level.clone();
        } else if level.starts_with("forloop:") {
            final_loop_type = level.clone();
        }

        if level == "whileloop" {
            final_loop_type = level.clone();
        } else if level.starts_with("whileloop:") {
            final_loop_type = level.clone();
        }
    }

    return final_loop_type;
}

pub struct Binding {
    Name: String,                  // name of the binding
    Type: String,                  // type of the underlying binding
    Mutable: bool,                 // binding declared as mutable?
    MutableElems: bool,            // does type support element (e.g. list) mutation?
    GlobalRef: bool,               // is binding a reference to a global
    GlobalBlkName: Option<String>, // name of the global block
    _Undef: bool,                  // declared as undefined?
    History: Vec<Event>,           // Tracks changes to the binding
}

pub fn new_binding(
    bname: &str,
    btype: &str,
    bmut: bool,
    bmut_elems: bool,
    bglobal_ref: bool,
    bglobal_blk_name: Option<&str>,
    bundef: bool,
) -> Binding {
    //
    let blkname = match bglobal_blk_name {
        Some(n) => Some(n.to_string()),
        None => None,
    };

    Binding {
        Name: bname.to_string(),
        Type: btype.to_string(),
        Mutable: bmut,
        MutableElems: bmut_elems,
        GlobalRef: bglobal_ref,
        GlobalBlkName: blkname,
        _Undef: bundef,
        History: vec![],
    }
}

impl Binding {
    pub fn PushEvent(&mut self, esrcfile: &str, eln_no: u64, etype: &str) {
        let ev: Event = new_event(esrcfile, eln_no, etype);
        self.History.push(ev);
    }

    pub fn GetDeclLn(&self) -> Option<u64> {
        for event in &self.History {
            match &event.ev_type[..] {
                "decl" | "decl/def" | "decl/undef" => {
                    return Some(event.ln_no);
                }
                _ => {}
            }
        }
        return None;
    }

    pub fn GetName(&self) -> String {
        return self.Name.clone();
    }

    pub fn GetVartype(&self) -> String {
        return self.Type.clone();
    }

    pub fn GetMutable(&self) -> bool {
        return self.Mutable;
    }

    pub fn GetMutableElems(&self) -> bool {
        return self.MutableElems;
    }

    pub fn GetGlobalRef(&self) -> bool {
        return self.GlobalRef;
    }

    pub fn GetGlobalBlkName(&self) -> Option<String> {
        return self.GlobalBlkName.clone();
    }

    fn eval_block_state(
        &self,
        level0: usize,
        state0: BindingState,
        levels0: Vec<String>,
        start: usize,
        stop: usize,
        debug: bool,
    ) -> BindingState {
        let ind: usize = start;
        let level: usize = level0;
        let eval_single: bool;

        let mut fnblk_state: BindingState;
        let mut ifblk_state: BindingState = new_binding_state();
        let mut elifblk_state: Vec<BindingState> = vec![];
        let mut elseblk_state: Option<BindingState> = None;
        let mut loopblk_state: BindingState;

        let mut state: BindingState = state0.clone();

        if debug {
            println!("<S> LEVELS :: `{:?}`", levels0);

            // match block {
            //     Some(ref b) => {
            //         println!("<> BLOCK :: `{}`", b);
            //     },
            //     None => {
            //         println!("<> BLOCK :: None");
            //     }
            // }
            println!("<> start, stop = ({}, {})", start, stop);
        }
        let mut open_tail: bool = false;
        let lvl_inds: Vec<usize> =
            get_level_event_indices(&self.History, ind, stop, debug, &mut open_tail);
        if debug {
            println!("lvl_inds = {:?}", lvl_inds);
        }

        if start == stop {
            eval_single = true;
        } else {
            eval_single = false;
        }

        if lvl_inds.len() == 0 {
            return state;
        }

        let mut ind0: usize = 0;
        let mut ind1: usize = 1;
        loop {
            let step_start: usize;
            let mut step_stop: usize;

            if eval_single {
                step_start = lvl_inds[0];
                step_stop = lvl_inds[0];
            } else if ind0 >= lvl_inds.len() {
                break;
            } else if ind1 >= lvl_inds.len() {
                step_start = lvl_inds[ind0];
                step_stop = lvl_inds[ind0];
            } else {
                step_start = lvl_inds[ind0];
                step_stop = lvl_inds[ind1];
            }

            //----------------------------------------------------------------//
            // If the final level-0 event is a block-opener (`if` / `elif` /  //
            // `else`) whose close was never recorded, the history was        //
            // truncated inside that block (i.e. the use-site lives in this   //
            // block). Its body therefore extends to `stop` and must be       //
            // evaluated as straight-line code on the current execution path. //
            //----------------------------------------------------------------//
            let is_open_tail: bool = open_tail && (ind0 + 1 >= lvl_inds.len());
            if is_open_tail {
                step_stop = stop;
            }

            if step_start >= self.History.len() {
                println!("SKIPPING A STEP!!!");
                return state0.clone();
            }

            let event: &Event = &self.History[step_start];
            let ev_type: &str = &event.ev_type[..];

            let ev_key: &str = if is_loop_label_event(ev_type) || ev_type.starts_with("break:") {
                match ev_type.find(':') {
                    Some(pos) => &ev_type[..pos],
                    None => ev_type,
                }
            } else {
                ev_type
            };

            if debug {
                // println!("    # Evaluating block [{step_start}-{step_stop}]...");
                // event.PrintEvent(0);

                let mut level_indent: String = "".to_string();
                for _ in 0..level {
                    level_indent = format!("    {}", level_indent);
                }
                println!("    |{}{} [{}]", level_indent, ev_type, lvl_inds[ind0]);
            }

            if is_open_tail {
                match ev_type {
                    "if" | "elif" | "else" => {
                        let mut sublevels: Vec<String> = levels0.clone();
                        sublevels.push(ev_type.to_string());

                        //----------------------------------------------------//
                        // The body runs up to `stop` and contains the use-   //
                        // site; evaluate it and fold the result in           //
                        // sequentially.                                      //
                        //----------------------------------------------------//
                        state = self.eval_block_state(
                            level + 1,
                            state.clone(),
                            sublevels,
                            step_start + 1,
                            stop,
                            debug,
                        );

                        if debug {
                            println!("<R> LEVELS :: `{:?}`", levels0);
                        }
                        break;
                    }
                    _ => {}
                }
            }

            match ev_key {
                "fn" => {
                    if debug {
                        println!("<s> start, stop = ({}, {})", step_start + 1, stop);
                    }

                    let mut sublevels: Vec<String> = levels0.clone();
                    sublevels.push("fn".to_string());

                    fnblk_state = self.eval_block_state(
                        level + 1,
                        state,
                        sublevels,
                        step_start + 1,
                        stop,
                        debug,
                    );
                    state = fnblk_state;

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }
                }
                "decl" => {}
                "decl/def" => {
                    if state.defined {
                        if debug {
                            println!("!!!!!!!!!!!!!!!!!! MULTI-DEF")
                        }
                        state.multi_def = true;
                    } else {
                        if debug {
                            println!("!!!!!!!!!!!!!!!!!! DEFINED")
                        }
                    }
                    state.defined = true;
                    state.maybe_def = false;
                    state.valid = true;
                    state.maybe_valid = false;
                }
                "def" => {
                    if debug {
                        println!("!!!!!!!!!!!!!!!!!! DEF")
                    }
                    if event_in_loop(&levels0) {
                        if state.defined {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-DEF [IN-LOOP]")
                            }
                            state.multi_def = true;
                        } else if state.loop_def {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-DEF2 [IN-LOOP]")
                            }
                            state.multi_def = true;
                        } else {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! LOOP DEF (NON-MULTI)")
                            }
                            state.loop_multi = true;
                            state.maybe_def = false;
                        }
                        state.loop_def = true;
                        state.valid = true;
                        state.maybe_valid = false;
                    } else {
                        if state.defined {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-DEF")
                            }
                            state.multi_def = true;
                        } else {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! DEFINED")
                            }
                        }
                        state.defined = true;
                        state.maybe_def = false;
                        state.valid = true;
                        state.maybe_valid = false;
                    }
                }
                "invalid" => {
                    if event_in_loop(&levels0) {
                        if state.valid {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-INVALID [IN-LOOP]")
                            }
                        } else if state.loop_invalid {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-INVALID [IN-LOOP]")
                            }
                        } else {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! LOOP INVALID (NON-MULTI)")
                            }
                        }
                        state.loop_invalid = true;
                    } else {
                        state.valid = false;
                        state.maybe_valid = false;
                    }
                }
                "use" => {
                    state.is_used = true;
                }
                "if" => {
                    let mut sublevels: Vec<String> = levels0.clone();
                    sublevels.push("if".to_string());

                    ifblk_state = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        step_start + 1,
                        step_stop,
                        debug,
                    );
                    elifblk_state = vec![];
                    elseblk_state = None;

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }

                    // println!("    if.def = {}, if.mult = {}, if.maybe = {}",
                    //     ifblk_state.defined,
                    //     ifblk_state.multi_def,
                    //     ifblk_state.maybe_def);
                }
                "elif" => {
                    let mut sublevels: Vec<String> = levels0.clone();
                    sublevels.push("elif".to_string());

                    let elif_state: BindingState = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        step_start + 1,
                        step_stop,
                        debug,
                    );
                    // println!("    elif.def = {}, elif.mult = {}, elif.maybe = {}",
                    //     elif_state.defined,
                    //     elif_state.multi_def,
                    //     elif_state.maybe_def);

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }

                    elifblk_state.push(elif_state);
                }
                "else" => {
                    let mut sublevels: Vec<String> = levels0.clone();
                    sublevels.push("else".to_string());

                    let else_state: BindingState = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        step_start + 1,
                        step_stop,
                        debug,
                    );

                    // println!("    else.def = {}, else.mult = {}, else.maybe = {}",
                    //     else_state.defined,
                    //     else_state.multi_def,
                    //     else_state.maybe_def);

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }

                    elseblk_state = Some(else_state);
                }
                "endif" => {
                    let mut all_def: bool = true;
                    let mut multi_def: bool = false;
                    let mut some_def: bool = false;
                    let mut some_loop_multi: bool = false;
                    let mut is_used: bool = false;
                    let mut inf_loop: bool = false;
                    let mut some_def_break: bool = false;
                    let mut all_def_break: bool = false;
                    //
                    let mut all_invalid: bool = true;
                    let mut some_invalid: bool = false;
                    let mut some_invalid_break: bool = false;
                    let mut all_invalid_break: bool = false;

                    if event_in_loop(&levels0) {
                        let final_loop_type: String = get_final_loop_type(&levels0);
                        if final_loop_type == "loop" || final_loop_type.starts_with("loop:") {
                            //
                            inf_loop = true;
                        }

                        // println!(" * inf_loop              = `{}`", inf_loop);
                        // println!(" * ifblk_state.loop_def  = `{}`", ifblk_state.loop_def);
                        // println!(" * ifblk_state.hit_break = `{}`", ifblk_state.hit_break);

                        //----------------------------------------------------//
                        // Update definitions within a LOOP                   //
                        //----------------------------------------------------//
                        if ifblk_state.loop_def {
                            some_def = true;
                            if inf_loop && ifblk_state.hit_break {
                                // println!("DEF BREAK = TRUE");
                                all_def_break = true;
                                some_def_break = true;
                            }
                        } else {
                            all_def = false;
                            //------------------------------------------------//
                            // A `maybe_def` earned inside a nested           //
                            // conditional must not be dropped by this merge; //
                            // it still counts as "assigned somewhere".       //
                            //------------------------------------------------//
                            if ifblk_state.maybe_def {
                                some_def = true;
                            }
                        }
                        if ifblk_state.multi_def {
                            multi_def = true;
                        }
                        if ifblk_state.loop_multi {
                            some_loop_multi = true;
                        }
                        if ifblk_state.is_used {
                            is_used = true;
                        }

                        // println!(" ~~~ POST_IF: all_def = `{}`", all_def);
                        for elifblk in &elifblk_state {
                            // println!(" * elifblk.loop_def  = `{}`", elifblk.loop_def);
                            // println!(" * elifblk.hit_break = `{}`", elifblk.hit_break);

                            if inf_loop && elifblk.hit_break {
                                if elifblk.loop_def {
                                    some_def_break = true;
                                } else {
                                    all_def_break = false;
                                }
                            }

                            if elifblk.loop_def {
                                some_def = true;
                            } else {
                                all_def = false;
                                if elifblk.maybe_def {
                                    some_def = true;
                                }
                            }
                            if elifblk.multi_def {
                                multi_def = true;
                            }
                            if elifblk.loop_multi {
                                some_loop_multi = true;
                            }
                            if elifblk.is_used {
                                is_used = true;
                            }
                        }

                        // println!(" ~~~ POST_ELIF: all_def = `{}`", all_def);
                        match elseblk_state {
                            Some(ref elseblk) => {
                                // println!(" * elseblk.loop_def  = `{}`", elseblk.loop_def);
                                // println!(" * elseblk.hit_break = `{}`", elseblk.hit_break);

                                if inf_loop && elseblk.hit_break {
                                    if elseblk.loop_def {
                                        some_def_break = true;
                                    } else {
                                        all_def_break = false;
                                    }
                                }

                                if elseblk.loop_def {
                                    some_def = true;
                                } else {
                                    all_def = false;
                                    if elseblk.maybe_def {
                                        some_def = true;
                                    }
                                }
                                if elseblk.multi_def {
                                    multi_def = true;
                                }
                                if elseblk.loop_multi {
                                    some_loop_multi = true;
                                }
                                if elseblk.is_used {
                                    is_used = true;
                                }
                            }
                            None => {
                                all_def = false;
                            }
                        }

                        //----------------------------------------------------//
                        // Update invalidations within a LOOP                 //
                        //----------------------------------------------------//
                        if ifblk_state.loop_invalid {
                            some_invalid = true;
                            if inf_loop && ifblk_state.hit_break {
                                // println!("DEF BREAK = TRUE");
                                all_invalid_break = true;
                                some_invalid_break = true;
                            }
                        } else {
                            all_invalid = false;
                        }

                        // println!(" ~~~ POST_IF: all_def = `{}`", all_def);
                        for elifblk in &elifblk_state {
                            // println!(" * elifblk.loop_def  = `{}`", elifblk.loop_def);
                            // println!(" * elifblk.hit_break = `{}`", elifblk.hit_break);

                            if inf_loop && elifblk.hit_break {
                                if elifblk.loop_invalid {
                                    some_invalid_break = true;
                                } else {
                                    all_invalid_break = false;
                                }
                            }

                            if elifblk.loop_invalid {
                                some_invalid = true;
                            } else {
                                all_invalid = false;
                            }
                        }

                        // println!(" ~~~ POST_ELIF: all_def = `{}`", all_def);
                        match elseblk_state {
                            Some(ref elseblk) => {
                                // println!(" * elseblk.loop_def  = `{}`", elseblk.loop_def);
                                // println!(" * elseblk.hit_break = `{}`", elseblk.hit_break);

                                if inf_loop && elseblk.hit_break {
                                    if elseblk.loop_invalid {
                                        some_invalid_break = true;
                                    } else {
                                        all_invalid_break = false;
                                    }
                                }

                                if elseblk.loop_invalid {
                                    some_invalid = true;
                                } else {
                                    all_invalid = false;
                                }
                            }
                            None => {
                                all_invalid = false;
                            }
                        }

                        // println!(" ~~~ POST_ELSE: all_def        = `{}`", all_def);
                        // println!(" ~~~ POST_ELSE: some_def       = `{}`", some_def);
                        // println!(" ~~~ POST_ELSE: all_def_break  = `{}`", all_def_break);
                        // println!(" ~~~ POST_ELSE: some_def_break = `{}`", some_def_break);
                    } else {
                        // println!(" --- EVALUATING ENDIF");

                        //----------------------------------------------------//
                        // Update definitions outside of a LOOP               //
                        //----------------------------------------------------//
                        if ifblk_state.defined {
                            some_def = true;
                        } else {
                            all_def = false;
                            //------------------------------------------------//
                            // Propagate nested `maybe_def` so a conditional  //
                            // assignment is not forgotten.                   //
                            //------------------------------------------------//
                            if ifblk_state.maybe_def {
                                some_def = true;
                            }
                        }
                        if ifblk_state.multi_def {
                            multi_def = true;
                        }
                        if ifblk_state.is_used {
                            is_used = true;
                        }

                        // println!(" ~~~ POST_IF: all_def = `{}`", all_def);
                        for elifblk in &elifblk_state {
                            if elifblk.defined {
                                some_def = true;
                            } else {
                                all_def = false;
                                if elifblk.maybe_def {
                                    some_def = true;
                                }
                            }
                            if elifblk.multi_def {
                                multi_def = true;
                            }
                            if elifblk.is_used {
                                is_used = true;
                            }
                        }

                        // println!(" ~~~ POST_ELIF: all_def = `{}`", all_def);
                        match elseblk_state {
                            Some(ref elseblk) => {
                                if elseblk.defined {
                                    some_def = true;
                                } else {
                                    all_def = false;
                                    if elseblk.maybe_def {
                                        some_def = true;
                                    }
                                }
                                if elseblk.multi_def {
                                    multi_def = true;
                                }
                                if elseblk.is_used {
                                    is_used = true;
                                }
                            }
                            None => {
                                all_def = false;
                            }
                        }

                        //----------------------------------------------------//
                        // Update invalidations outside of a LOOP             //
                        //----------------------------------------------------//
                        if !ifblk_state.valid {
                            some_invalid = true;
                        } else {
                            all_invalid = false;
                        }

                        // println!(" ~~~ POST_IF: all_def = `{}`", all_def);
                        for elifblk in &elifblk_state {
                            if !elifblk.valid {
                                some_invalid = true;
                            } else {
                                all_invalid = false;
                            }
                        }

                        // println!(" ~~~ POST_ELIF: all_def = `{}`", all_def);
                        match elseblk_state {
                            Some(ref elseblk) => {
                                if !elseblk.valid {
                                    some_invalid = true;
                                } else {
                                    all_invalid = false;
                                }
                            }
                            None => {
                                all_invalid = false;
                            }
                        }

                        // println!(" ~~~ POST_ELSE: all_def = `{}`", all_def);
                    }

                    //--------------------------------------------------------//
                    // Update general state information                       //
                    //--------------------------------------------------------//
                    if all_def_break {
                        if state.defined {
                            state.multi_def = true;
                        }
                        state.loop_def = true;
                    } else if some_def_break {
                        if state.defined {
                            state.multi_def = true;
                            state.maybe_def = false;
                        } else {
                            state.maybe_def = true;
                        }
                    } else if all_def {
                        state.defined = true;
                        state.maybe_def = false;
                    } else if some_def {
                        if !state.defined {
                            state.maybe_def = true;
                        }
                    }

                    //--------------------------------------------------------//
                    // A `loop_multi` earned inside a nested conditional must //
                    // survive this merge, so the enclosing loop knows the    //
                    // binding is assigned more than once.                    //
                    //                                                        //
                    // EXCEPTION: when all_def_break is true every branch     //
                    // defines AND breaks, so the infinite loop exits on the  //
                    // first iteration and the binding is assigned exactly    //
                    // once — loop_multi must not survive that merge.         //
                    //--------------------------------------------------------//
                    if some_loop_multi && !all_def_break {
                        state.loop_multi = true;
                    }

                    if debug {
                        if multi_def {
                            println!("!!!!!!!!!!!!!!!!!! MULTI-DEF [ENDIF]")
                        }
                    }

                    if multi_def {
                        state.multi_def = true;
                    }
                    if is_used {
                        state.is_used = true;
                    }

                    //--------------------------------------------------------//
                    // Update invalid state information                       //
                    //--------------------------------------------------------//
                    if all_invalid_break {
                        state.valid = false;
                        state.maybe_valid = false;
                        state.loop_invalid = true;
                    } else if some_invalid_break {
                        state.maybe_valid = true;
                    } else if all_invalid {
                        state.valid = false;
                        state.maybe_valid = false;
                    } else if some_invalid {
                        if state.valid {
                            state.maybe_valid = true;
                        }
                    }

                    // println!(" ^^^ all_def   = {}", all_def);
                    // println!(" ^^^ multi_def = {}", multi_def);
                    // println!(" ^^^ some_def  = {}", some_def);
                    // println!(" ^^^ is_used   = {}", is_used);
                }
                "forloop" => {
                    let next_start: usize = step_start + 1;
                    let mut sublevels: Vec<String> = levels0.clone();

                    sublevels.push(event.ev_type.clone());
                    loopblk_state = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        next_start,
                        stop,
                        debug,
                    );

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }

                    // println!("    loop.def = {}, loop.loop_def = {}, loop.mult = {}, loop.maybe = {}, loop.used = {}",
                    //     loopblk_state.defined,
                    //     loopblk_state.loop_def,
                    //     loopblk_state.multi_def,
                    //     loopblk_state.maybe_def,
                    //     loopblk_state.is_used);

                    if loopblk_state.loop_def || (loopblk_state.defined && !state.defined) {
                        if state.defined {
                            state.multi_def = true;
                            state.maybe_def = false;
                        } else {
                            if loopblk_state.multi_def {
                                state.multi_def = true;
                                state.maybe_def = false;
                            } else if loopblk_state.loop_multi {
                                state.multi_def = true;
                            }
                            if loopblk_state.maybe_def {
                                state.maybe_def = true;
                            }
                        }
                        state.defined = true;
                        state.maybe_def = false;
                        state.valid = true;
                        state.maybe_valid = false;
                        state.loop_def = true;
                        state.loop_multi = true;
                        state.multi_def = true;
                    } else if loopblk_state.maybe_def {
                        state.maybe_def = true;
                        if loopblk_state.multi_def || loopblk_state.loop_multi {
                            state.multi_def = true;
                        }
                    }

                    if loopblk_state.multi_def {
                        state.multi_def = true;
                    }

                    if loopblk_state.is_used {
                        state.is_used = true;
                    }
                }
                "loop" => {
                    let next_start: usize = step_start + 1;
                    let mut sublevels: Vec<String> = levels0.clone();

                    sublevels.push(event.ev_type.clone());
                    loopblk_state = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        next_start,
                        stop,
                        debug,
                    );

                    // println!("    loop.def = {}, loop.loop_def = {}, loop.mult = {}, loop.maybe = {}, loop.used = {}",
                    //     loopblk_state.defined,
                    //     loopblk_state.loop_def,
                    //     loopblk_state.multi_def,
                    //     loopblk_state.maybe_def,
                    //     loopblk_state.is_used);

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                    }

                    if event_in_loop(&levels0) {
                        // if loopblk_state.defined || loopblk_state.loop_def {
                        if loopblk_state.loop_def {
                            if debug {
                                println!("!!!!!!!!!!!!!!!!!! MULTI-DEF??? [IN-LOOP]")
                            }
                            state.loop_multi = true;

                            if state.defined {
                                state.multi_def = true;
                            } else {
                                if loopblk_state.multi_def {
                                    state.multi_def = true;
                                } else if loopblk_state.loop_multi {
                                    state.multi_def = true;
                                }
                            }
                            state.defined = true;
                            state.maybe_def = false;
                            loopblk_state.maybe_def = false;
                            state.valid = true;
                            state.maybe_valid = false;
                        }
                        if loopblk_state.maybe_def {
                            state.maybe_def = true;
                        }
                        if loopblk_state.is_used {
                            state.is_used = true;
                        }
                    } else {
                        if loopblk_state.loop_def {
                            if state.defined {
                                state.multi_def = true;
                            }
                            state.defined = true;
                            state.maybe_def = false;
                            loopblk_state.maybe_def = false;
                            state.valid = true;
                            state.maybe_valid = false;
                        } else if loopblk_state.defined {
                            state.defined = true;
                            state.maybe_def = false;
                            loopblk_state.maybe_def = false;
                            state.valid = true;
                            state.maybe_valid = false;
                        }

                        if loopblk_state.multi_def || loopblk_state.loop_multi {
                            state.multi_def = true;
                        }

                        if loopblk_state.maybe_def {
                            state.maybe_def = true;
                        }
                        if loopblk_state.is_used {
                            state.is_used = true;
                        }
                    }
                }
                "whileloop" => {
                    let next_start: usize = step_start + 1;
                    let mut sublevels: Vec<String> = levels0.clone();

                    sublevels.push(event.ev_type.clone());
                    loopblk_state = self.eval_block_state(
                        level + 1,
                        state.clone(),
                        sublevels,
                        next_start,
                        stop,
                        debug,
                    );

                    if debug {
                        println!("<R> LEVELS :: `{:?}`", levels0);
                        println!("  WHILE  loop.def = {}, loop.loop_def = {}, loop.mult = {}, loop.maybe = {}, loop.used = {}",
                            loopblk_state.defined,
                            loopblk_state.loop_def,
                            loopblk_state.multi_def,
                            loopblk_state.maybe_def,
                            loopblk_state.is_used);
                    }

                    if loopblk_state.loop_def || (loopblk_state.defined && !state.defined) {
                        if state.defined {
                            state.multi_def = true;
                        } else {
                            if loopblk_state.multi_def {
                                state.multi_def = true;
                            } else if loopblk_state.loop_multi {
                                state.multi_def = true;
                            }
                            if loopblk_state.maybe_def {
                                state.maybe_def = true;
                            }
                        }
                        state.defined = true;
                        state.valid = true;
                        state.maybe_valid = false;
                        state.loop_def = true;
                        state.loop_multi = true;
                        state.multi_def = true;
                    } else {
                        if loopblk_state.multi_def {
                            state.multi_def = true;
                        }
                        if loopblk_state.maybe_def {
                            state.maybe_def = true;
                            if loopblk_state.loop_multi {
                                state.multi_def = true;
                            }
                        }
                    }

                    if loopblk_state.is_used {
                        state.is_used = true;
                    }
                }
                "break" => {
                    if get_final_level(&levels0) == "loop"
                        || get_final_level(&levels0).starts_with("loop:")
                    {
                        //
                        state.loop_multi = false;
                        break;
                    } else if get_final_level(&levels0) == "forloop"
                        || get_final_level(&levels0).starts_with("forloop:")
                    {
                        //
                        state.loop_multi = false;
                        break;
                    } else if get_final_level(&levels0) == "whileloop"
                        || get_final_level(&levels0).starts_with("whileloop:")
                    {
                        //
                        state.loop_multi = false;
                        break;
                    }

                    match &get_final_level(&levels0)[..] {
                        "if" => {
                            // println!("BREAK TYPE: IF!!!");
                            state.hit_break = true;
                            break;
                        }
                        "elif" => {
                            // println!("BREAK TYPE: IF!!!");
                            state.hit_break = true;
                            break;
                        }
                        "else" => {
                            // println!("BREAK TYPE: IF!!!");
                            state.hit_break = true;
                            break;
                        }
                        _ => {
                            println!("UNHANDLED BREAK TYPE: `{}`", &get_final_level(&levels0)[..]);
                        }
                    }
                }
                "endloop" => {}
                "endfn" => {}
                "unlock" => {}

                &_ => {
                    if ev_type.starts_with("sliceof ") {
                        state.valid = true;
                        state.maybe_valid = false;
                        state.slice_of = ev_type[8..].to_string();
                    } else if ev_type.starts_with("locked:") {
                        // lock placed on a binding
                    } else {
                        println!("UNHANDLED: `{}`", ev_type);
                    }
                }
            }

            if eval_single {
                break;
            }

            ind0 += 1;
            ind1 += 1;
        }

        return state;
    }

    pub fn GetState(&self, debug: bool) -> BindingState {
        let start: usize = 0;
        let stop: usize = self.History.len() - 1;
        let level: usize = 0;
        let levels0: Vec<String> = vec![];

        let state0: BindingState = new_binding_state();

        let mut state: BindingState =
            self.eval_block_state(level, state0, levels0, start, stop, debug);

        let mut lock_count: usize = 0;
        let mut lock_lines: Vec<u64> = vec![];
        for event in &self.History {
            let ev_type: &str = &event.ev_type[..];

            if ev_type == "unlock" {
                lock_count -= 1;
                lock_lines.pop();
            } else if ev_type.starts_with("locked:") {
                lock_count += 1;
                lock_lines.push(event.ln_no);
            }
        }

        if lock_count > 0 {
            state.locked = true;
            state.lock_ln = lock_lines.pop().unwrap();
        }

        return state;
    }

    pub fn PrintHistory(&self) {
        println!();
        println!();
        println!();
        println!();
        println!(" `{}` <------", self.Name);
        println!();

        let mut ind_lvl: u64 = 0;

        for event in &self.History {
            match &event.ev_type[..] {
                "if" | "elif" | "else" | "loop" => {
                    if ind_lvl > 0 {
                        ind_lvl -= 1;
                    }
                }
                "endif" | "endloop" => {
                    if ind_lvl > 0 {
                        ind_lvl -= 1;
                    }
                }
                _ => {}
            }

            event.PrintEvent(ind_lvl);

            match &event.ev_type[..] {
                "if" | "elif" | "else" | "loop" => {
                    ind_lvl += 1;
                }
                "endif" => {
                    // ind_lvl -= 1;
                }
                _ => {}
            }
        }

        println!();
        // let state: BindingState = self.GetState(true); // debug ON
        let state: BindingState = self.GetState(false); // debug OFF

        println!();
        println!("    [DEFINED] ........................ {}", state.defined);
        println!("    [MULTI_DEF] ...................... {}", state.multi_def);
        println!("    [MAYBE_DEF] ...................... {}", state.maybe_def);
        if state.slice_of.len() > 0 {
            println!(
                "    [SLICE_OF] ....................... `{}`",
                state.slice_of
            );
        }
        println!("    [VALID] .......................... {}", state.valid);
        println!(
            "    [MAYBE_VALID] .................... {}",
            state.maybe_valid
        );
        println!("    [IS_USED] ........................ {}", state.is_used);
        println!("    [LOCKED] ......................... {}", state.locked);
        println!();
    }
}

pub fn bind_name_is_reserved(bname: &str) -> bool {
    return match bname {
        "as" | "break" | "continue" | "def" | "else" | "false" | "fn" | "for" | "if" | "let"
        | "loop" | "mut" | "panic" | "return" | "throw" | "todo" | "true" | "while" => true,
        _ => false,
    };
}
