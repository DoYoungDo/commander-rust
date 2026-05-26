use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

pub type Action = Box<dyn FnMut(&mut Context)>;
pub type ActionE = Box<dyn FnMut(&mut Context) -> Result<(), String>>;

pub struct Command {
    name: String,
    version: String,
    description: String,
    parent: Option<*mut Command>,
    arguments: Arguments,
    options: Options,
    sub_commands: Commands,
    action_fn: Option<ActionE>,
    custom_help_fn: Option<ActionE>,
}

pub type Commands = Vec<Box<Command>>;
pub type Arguments = Vec<Argument>;
pub type Options = Vec<OptionDef>;

#[derive(Clone, Debug, PartialEq)]
pub enum VaraintValue {
    Empty,
    String(String),
    Int(i64),
    Bool(bool),
    Float(f64),
    Array(Vec<Varaint>),
    Object(HashMap<String, Varaint>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Varaint {
    value: VaraintValue,
}

impl Default for Varaint {
    fn default() -> Self {
        Self {
            value: VaraintValue::Empty,
        }
    }
}

impl Varaint {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn from_string(value: String) -> Self {
        Self {
            value: VaraintValue::String(value),
        }
    }

    pub fn from_int(value: i64) -> Self {
        Self {
            value: VaraintValue::Int(value),
        }
    }

    pub fn from_bool(value: bool) -> Self {
        Self {
            value: VaraintValue::Bool(value),
        }
    }

    pub fn from_float(value: f64) -> Self {
        Self {
            value: VaraintValue::Float(value),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self.value, VaraintValue::Empty)
    }

    pub fn is_string(&self) -> bool {
        matches!(self.value, VaraintValue::String(_))
    }

    #[allow(clippy::inherent_to_string)]
    pub fn to_string(&self) -> String {
        match &self.value {
            VaraintValue::String(value) => value.clone(),
            _ => panic!("interface conversion: value is not string"),
        }
    }

    pub fn is_int(&self) -> bool {
        matches!(self.value, VaraintValue::Int(_))
    }

    pub fn to_int(&self) -> i64 {
        match self.value {
            VaraintValue::Int(value) => value,
            _ => panic!("interface conversion: value is not int"),
        }
    }

    pub fn is_bool(&self) -> bool {
        matches!(self.value, VaraintValue::Bool(_))
    }

    pub fn to_bool(&self) -> bool {
        match self.value {
            VaraintValue::Bool(value) => value,
            _ => panic!("interface conversion: value is not bool"),
        }
    }

    pub fn is_float(&self) -> bool {
        matches!(self.value, VaraintValue::Float(_))
    }

    pub fn to_float(&self) -> f64 {
        match self.value {
            VaraintValue::Float(value) => value,
            _ => panic!("interface conversion: value is not float64"),
        }
    }

    pub fn force_to_string(&self) -> String {
        match &self.value {
            VaraintValue::Empty => "".to_string(),
            VaraintValue::String(value) => value.clone(),
            VaraintValue::Int(value) => value.to_string(),
            VaraintValue::Bool(value) => value.to_string(),
            VaraintValue::Float(value) => value.to_string(),
            VaraintValue::Array(value) => format!("{:?}", value),
            VaraintValue::Object(value) => format!("{:?}", value),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Argument {
    name: String,
    desc: String,
    default_value: Varaint,
    multi_value: bool,
    value_required: bool,
}

#[derive(Clone, Debug)]
pub struct OptionDef {
    name: String,
    alias: String,
    desc: String,
    default_value: Varaint,
    value_required: bool,
    value_name: String,
}

pub struct Context {
    cmd: *mut Command,
    parsed_args: Vec<Varaint>,
    parsed_opts: HashMap<String, Varaint>,
}

struct ParseOption {
    strict: bool,
}

pub fn new(name: &str) -> Box<Command> {
    let mut c = Box::new(Command {
        name: name.to_string(),
        version: String::new(),
        description: String::new(),
        parent: None,
        arguments: vec![],
        options: vec![],
        sub_commands: vec![],
        action_fn: None,
        custom_help_fn: None,
    });
    c.options("-h, --help", "display help for command", Varaint::empty());
    c
}

pub fn new_from_json(json_data: &str) -> Box<Command> {
    new_from_json_inner(json_data)
}

impl Command {
    pub fn name(&mut self, name: &str) -> &mut Self {
        self.name = name.to_string();
        self
    }

    pub fn custom_help(&mut self, hp: ActionE) -> &mut Self {
        self.custom_help_fn = Some(hp);
        self
    }

    pub fn version(&mut self, version: &str) -> &mut Self {
        self.version = version.to_string();
        self.options(
            "-V, --version",
            "output the version number",
            Varaint::empty(),
        );
        self
    }

    pub fn description(&mut self, description: &str) -> &mut Self {
        self.description = description.to_string();
        self
    }

    pub fn arguments(&mut self, name: &str, desc: &str, default_value: Varaint) -> &mut Self {
        self.arguments_inner(name, desc, default_value)
    }

    pub fn options(&mut self, flag: &str, desc: &str, default_value: Varaint) -> &mut Self {
        self.options_inner(flag, desc, default_value)
    }

    pub fn command(&mut self, name_and_arg: &str, desc: &str) -> &mut Command {
        self.command_inner(name_and_arg, desc)
    }

    pub fn child(&mut self, name: &str) -> Option<&mut Command> {
        self.sub_commands
            .iter_mut()
            .find(|cmd| cmd.name == name)
            .map(|cmd| cmd.as_mut())
    }

    pub fn parent(&mut self) -> Option<&mut Command> {
        self.parent.map(|parent| unsafe { &mut *parent })
    }

    pub fn action(&mut self, mut call: Option<Action>) -> &mut Self {
        if call.is_none() {
            self.action_fn = None;
            return self;
        }
        self.action_fn = Some(Box::new(move |ctx: &mut Context| {
            call.as_mut().unwrap()(ctx);
            Ok(())
        }));
        self
    }

    pub fn action_e(&mut self, call: ActionE) -> &mut Self {
        self.action_fn = Some(call);
        self
    }

    pub fn parse(&mut self, args: &[String]) -> Result<(), String> {
        self.parse_inner(args, &ParseOption { strict: false })
    }

    pub fn parse_strict(&mut self, args: &[String]) -> Result<(), String> {
        self.parse_inner(args, &ParseOption { strict: true })
    }

    fn arguments_inner(&mut self, name: &str, desc: &str, default_value: Varaint) -> &mut Self {
        let mut arg = new_argument(name).unwrap_or_else(|err| panic!("{}", err));
        if arguments_has(&self.arguments, &arg.name) {
            panic!("argument {} already exists", arg.name);
        }

        arg.desc = desc.to_string();
        arg.default_value = default_value;
        self.arguments.push(arg);
        self
    }

    fn options_inner(&mut self, flag: &str, desc: &str, default_value: Varaint) -> &mut Self {
        let mut option = new_option(flag).unwrap_or_else(|err| panic!("{}", err));
        if options_has(&self.options, &option.name) {
            panic!("option {} already exists", option.name);
        }

        option.desc = desc.to_string();
        option.default_value = default_value;
        self.options.push(option);
        self
    }

    fn command_inner(&mut self, name_and_arg: &str, desc: &str) -> &mut Command {
        let mut cmd =
            new_command_with_name_and_arg(name_and_arg).unwrap_or_else(|err| panic!("{}", err));
        if commands_has(&self.sub_commands, &cmd.name) {
            panic!("command already exists");
        }

        cmd.description(desc);
        cmd.parent = Some(self as *mut Command);
        self.sub_commands.push(cmd);
        self.sub_commands.last_mut().unwrap().as_mut()
    }

    fn find_option_by_name(&self, name: &str) -> Option<&OptionDef> {
        self.options.iter().find(|opt| opt.name == name)
    }

    fn find_option_by_alias(&self, alias: &str) -> Option<&OptionDef> {
        self.options.iter().find(|opt| opt.alias == alias)
    }

    fn parse_inner(&mut self, args: &[String], parse_opt: &ParseOption) -> Result<(), String> {
        let mut ctx = new_context(self);
        let declare_arg_len = self.arguments.len();
        let re_long_opt = Regex::new(r"^--([a-zA-Z][a-zA-Z-]*)(?:=(.+))?$").unwrap();
        let re_short_opt = Regex::new(r"^-([a-zA-Z]+)(?:=(.+))?$").unwrap();
        let re_command = Regex::new(r"^([a-zA-Z][a-zA-Z\d]*)$").unwrap();

        let mut flag_end = false;
        let mut i = 0;
        while i < args.len() {
            let token = &args[i];

            if token == "--" {
                flag_end = true;
                i += 1;
                continue;
            }

            if flag_end {
                ctx.parsed_args.push(parse_value(token));
                i += 1;
                continue;
            }

            if let Some(m) = re_command.captures(token) {
                let name = m.get(1).unwrap().as_str();
                if let Some(sub) = self.sub_commands.iter_mut().find(|cmd| cmd.name == name) {
                    return sub.parse_inner(&args[i + 1..], parse_opt);
                }
            }

            if let Some(m) = re_long_opt.captures(token) {
                let name = m.get(1).unwrap().as_str().to_string();
                let inline_val = m.get(2).map(|v| v.as_str().to_string()).unwrap_or_default();
                let opt = self.find_option_by_name(&name).cloned();
                if opt.is_none() {
                    if parse_opt.strict {
                        return Err(format!("unknown option: {}", token));
                    }
                    eprintln!("warning: unknown option: --{}", name);
                    i += 1;
                    continue;
                }
                let opt = opt.unwrap();
                if opt.value_name.is_empty() {
                    ctx.parsed_opts
                        .insert(name.clone(), Varaint::from_bool(true));
                    if !inline_val.is_empty() && parse_opt.strict {
                        return Err(format!("option {} does not accept a value", token));
                    }
                    i += 1;
                    continue;
                }

                if !inline_val.is_empty() {
                    ctx.parsed_opts
                        .insert(name.clone(), parse_value(&inline_val));
                    i += 1;
                    continue;
                }

                let next_i = i + 1;
                if next_i < args.len() {
                    let next_token = &args[next_i];
                    if next_token != "--"
                        && !re_long_opt.is_match(next_token)
                        && !re_short_opt.is_match(next_token)
                    {
                        ctx.parsed_opts
                            .insert(name.clone(), parse_value(next_token));
                        i = next_i + 1;
                        continue;
                    }
                }

                if !opt.default_value.is_empty() {
                    ctx.parsed_opts
                        .insert(name.clone(), opt.default_value.clone());
                    i += 1;
                    continue;
                }

                if opt.value_required {
                    return Err(format!("option {} requires a value", token));
                }
                ctx.parsed_opts
                    .insert(name.clone(), Varaint::from_bool(true));
                i += 1;
                continue;
            }

            if let Some(m) = re_short_opt.captures(token) {
                let aliases = m.get(1).unwrap().as_str().to_string();
                let inline_val = m.get(2).map(|v| v.as_str().to_string()).unwrap_or_default();
                let chars: Vec<char> = aliases.chars().collect();

                for a in chars.iter().take(chars.len().saturating_sub(1)) {
                    let alias = a.to_string();
                    let opt = self.find_option_by_alias(&alias).cloned();
                    if opt.is_none() {
                        if parse_opt.strict {
                            return Err(format!("unknown option alias: -{}", alias));
                        }
                        eprintln!("warning: unknown option: -{}", alias);
                        continue;
                    }
                    let opt = opt.unwrap();

                    if opt.value_name.is_empty() {
                        ctx.parsed_opts
                            .insert(opt.name.clone(), Varaint::from_bool(true));
                        continue;
                    }

                    if !opt.default_value.is_empty() {
                        ctx.parsed_opts
                            .insert(opt.name.clone(), opt.default_value.clone());
                        continue;
                    }

                    if opt.value_required {
                        return Err(format!("option {} requires a value", token));
                    }
                    ctx.parsed_opts
                        .insert(opt.name.clone(), Varaint::from_bool(true));
                }

                let last = chars.last().unwrap().to_string();
                let opt = self.find_option_by_alias(&last).cloned();
                if opt.is_none() {
                    if parse_opt.strict {
                        return Err(format!("unknown option alias: -{}", last));
                    }
                    eprintln!("warning: unknown option: -{}", last);
                    i += 1;
                    continue;
                }
                let opt = opt.unwrap();

                if opt.value_name.is_empty() {
                    ctx.parsed_opts
                        .insert(opt.name.clone(), Varaint::from_bool(true));
                    if !inline_val.is_empty() && parse_opt.strict {
                        return Err(format!("option {} does not accept a value", token));
                    }
                    i += 1;
                    continue;
                }

                if !inline_val.is_empty() {
                    ctx.parsed_opts
                        .insert(opt.name.clone(), parse_value(&inline_val));
                    i += 1;
                    continue;
                }

                let next_i = i + 1;
                if next_i < args.len() {
                    let next_token = &args[next_i];
                    if next_token != "--"
                        && !re_long_opt.is_match(next_token)
                        && !re_short_opt.is_match(next_token)
                    {
                        ctx.parsed_opts
                            .insert(opt.name.clone(), parse_value(next_token));
                        i = next_i + 1;
                        continue;
                    }
                }

                if !opt.default_value.is_empty() {
                    ctx.parsed_opts
                        .insert(opt.name.clone(), opt.default_value.clone());
                    i += 1;
                    continue;
                }

                if opt.value_required {
                    return Err(format!("option {} requires a value", token));
                }
                ctx.parsed_opts
                    .insert(opt.name.clone(), Varaint::from_bool(true));
                i += 1;
                continue;
            }

            ctx.parsed_args.push(parse_value(token));
            i += 1;
        }

        if parse_opt.strict {
            let parse_arg_len = ctx.parsed_args.len();
            if declare_arg_len == 0 && parse_arg_len > 0 {
                return Err(format!(
                    "argument is not expected, but got {}",
                    parse_arg_len
                ));
            } else if declare_arg_len > 0
                && parse_arg_len > declare_arg_len
                && !self.arguments[declare_arg_len - 1].multi_value
            {
                return Err(format!(
                    "{} arguments is expected, but got {}",
                    declare_arg_len, parse_arg_len
                ));
            }
        }

        for arg in self.arguments.iter().skip(ctx.parsed_args.len()) {
            if arg.default_value.is_empty() {
                continue;
            }
            ctx.parsed_args.push(arg.default_value.clone());
        }

        if ctx.parsed_opts.contains_key("help") {
            if let Some(custom_help_fn) = self.custom_help_fn.as_mut() {
                return custom_help_fn(&mut ctx);
            }
            print!("{}", self.help_text());
            return Ok(());
        }
        if ctx.parsed_opts.contains_key("version") {
            println!("{}", self.version);
            return Ok(());
        }

        for (index, arg) in self.arguments.iter().enumerate() {
            if arg.value_required && index >= ctx.args().len() {
                return Err(format!("argument <{}> is required", arg.name));
            }
        }

        if let Some(action_fn) = self.action_fn.as_mut() {
            return action_fn(&mut ctx);
        }
        Ok(())
    }

    fn help_text(&self) -> String {
        let mut b = String::new();

        let mut full_name = self.name.clone();
        let mut p = self.parent;
        while let Some(parent) = p {
            unsafe {
                full_name = format!("{} {}", (*parent).name, full_name);
                p = (*parent).parent;
            }
        }

        let mut usage = format!("Usage: {}", full_name);
        if self.has_custom_options() {
            usage.push_str(" [options]");
        }
        if !self.sub_commands.is_empty() {
            usage.push_str(" [command]");
        }
        for arg in &self.arguments {
            if arg.value_required {
                if arg.multi_value {
                    usage.push_str(&format!(" <{}...>", arg.name));
                } else {
                    usage.push_str(&format!(" <{}>", arg.name));
                }
            } else if arg.multi_value {
                usage.push_str(&format!(" [{}...]", arg.name));
            } else {
                usage.push_str(&format!(" [{}]", arg.name));
            }
        }
        b.push_str(&format!("{}\n", usage));

        if !self.description.is_empty() {
            b.push_str(&format!("\n{}\n", self.description));
        }

        write_rows(&mut b, "Arguments:", argument_rows(&self.arguments));
        write_rows(&mut b, "Options:", option_rows(&self.options));
        write_rows(&mut b, "Commands:", command_rows(&self.sub_commands));
        b
    }

    fn has_custom_options(&self) -> bool {
        self.options.iter().any(|opt| opt.name != "help")
    }
}

impl Context {
    pub fn args(&self) -> &[Varaint] {
        &self.parsed_args
    }

    pub fn opt(&self, name: &str) -> Varaint {
        self.parsed_opts.get(name).cloned().unwrap_or_default()
    }

    pub fn command(&mut self) -> &mut Command {
        unsafe { &mut *self.cmd }
    }
}

fn new_context(cmd: &mut Command) -> Context {
    Context {
        cmd: cmd as *mut Command,
        parsed_args: vec![],
        parsed_opts: HashMap::new(),
    }
}

pub fn new_argument(text: &str) -> Result<Argument, String> {
    let pattern = Regex::new(
        r"^\s*(?:(?:\[([a-zA-Z][a-zA-Z\d]+)(\.\.\.)?\])|(?:<([a-zA-Z][a-zA-Z\d]+)(\.\.\.)?>))\s*$",
    )
    .unwrap();
    let group = pattern
        .captures(text)
        .ok_or_else(|| format!("invalid argument name :{}", text))?;

    let name = if let Some(value) = group.get(1) {
        value.as_str().to_string()
    } else if let Some(value) = group.get(3) {
        value.as_str().to_string()
    } else {
        panic!("invalid argument name :{}", text);
    };
    let multi_value = group.get(2).is_some() || group.get(4).is_some();
    let value_required = group.get(3).is_some();

    Ok(Argument {
        name,
        desc: String::new(),
        default_value: Varaint::empty(),
        multi_value,
        value_required,
    })
}

pub fn new_option(flag: &str) -> Result<OptionDef, String> {
    let pattern = Regex::new(r"^\s*(?:(?:-([a-zA-Z])(?:(?:\s+)|(?:\s*,\s*))\-\-([a-zA-Z-]+)\s+(?:\[\s*([a-zA-Z]+)\s*\]|<\s*([a-zA-Z]+)\s*>))|(?:-([a-zA-Z])(?:(?:\s+)|(?:\s*,\s*))\-\-([a-zA-Z-]+))|(?:\-\-([a-zA-Z-]+)\s+(?:(?:\[\s*([a-zA-Z]+)\s*\])|(?:\<\s*([a-zA-Z]+)\s*\>)))|(?:\-\-([a-zA-Z-]+)))\s*$").unwrap();
    let group = pattern
        .captures(flag)
        .ok_or_else(|| format!("invalid option flag :{}", flag))?;
    let try_group = |indexes: &[usize]| -> String {
        for index in indexes {
            if let Some(value) = group.get(*index) {
                return value.as_str().to_string();
            }
        }
        String::new()
    };

    let name = {
        let n = try_group(&[2, 6, 7, 10]);
        if !n.is_empty() {
            n
        } else {
            panic!("invalid option flag :{}", flag);
        }
    };
    let alias = try_group(&[1, 5]);
    let value_name = try_group(&[3, 4, 8, 9]);
    let value_required = group.get(4).is_some() || group.get(9).is_some();

    Ok(OptionDef {
        name,
        alias,
        desc: String::new(),
        default_value: Varaint::empty(),
        value_required,
        value_name,
    })
}

fn new_command_with_name_and_arg(name_and_arg: &str) -> Result<Box<Command>, String> {
    let pattern = Regex::new(r"^\s*([a-zA-Z][a-zA-Z\d]+)\s*((?:\[[a-zA-Z][a-zA-Z\d]+(?:\.\.\.)?\])|(?:<[a-zA-Z][a-zA-Z\d]+(?:\.\.\.)?>))?\s*$").unwrap();
    let group = pattern
        .captures(name_and_arg)
        .ok_or_else(|| format!("invalid option nameAndArg :{}", name_and_arg))?;
    let name = group
        .get(1)
        .map(|value| value.as_str().to_string())
        .unwrap_or_else(|| panic!("invalid option nameAndArg :{}", name_and_arg));
    let arg = group
        .get(2)
        .map(|value| value.as_str().to_string())
        .unwrap_or_default();

    let mut cmd = new(&name);
    if !arg.is_empty() {
        cmd.arguments(&arg, "", Varaint::empty());
    }
    Ok(cmd)
}

fn parse_value(s: &str) -> Varaint {
    if let Ok(value) = s.parse::<i64>() {
        return Varaint::from_int(value);
    }
    if let Ok(value) = s.parse::<f64>() {
        return Varaint::from_float(value);
    }
    if s == "true" {
        return Varaint::from_bool(true);
    }
    if s == "false" {
        return Varaint::from_bool(false);
    }
    Varaint::from_string(s.to_string())
}

fn new_from_json_inner(json_data: &str) -> Box<Command> {
    let json_cmd: Value = serde_json::from_str(json_data).unwrap_or_else(|err| panic!("{}", err));
    let mut c = new(required_string(&json_cmd, "name"));
    init_cmd(&mut c, &json_cmd);
    c
}

fn init_cmd(cmd: &mut Command, json_cmd: &Value) {
    if let Some(version) = optional_string(json_cmd, "version") {
        cmd.version(&version);
    }
    if let Some(description) = optional_string(json_cmd, "description") {
        cmd.description(&description);
    }
    if let Some(arguments) = json_cmd.get("arguments").and_then(Value::as_array) {
        for arg in arguments {
            init_argument(cmd, arg);
        }
    }
    if let Some(options) = json_cmd.get("options").and_then(Value::as_array) {
        for opt in options {
            init_option(cmd, opt);
        }
    }
    if let Some(commands) = json_cmd.get("commands").and_then(Value::as_array) {
        for child in commands {
            let child_cmd = cmd.command(required_string(child, "name"), "");
            init_cmd(child_cmd, child);
        }
    }
}

fn init_argument(cmd: &mut Command, json_arg: &Value) {
    let name = required_string(json_arg, "name");
    let desc = optional_string(json_arg, "desc").unwrap_or_default();
    let multi_value = json_arg
        .get("multiValue")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let value_required = json_arg
        .get("valueRequired")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let display_name = if value_required {
        format!("<{}{}>", name, if_el(multi_value, "...", ""))
    } else {
        format!("[{}{}]", name, if_el(multi_value, "...", ""))
    };
    let default_value = json_arg
        .get("defaultValue")
        .map(normalize_json_value)
        .unwrap_or_default();
    cmd.arguments(&display_name, &desc, default_value);
}

fn init_option(cmd: &mut Command, json_opt: &Value) {
    let name = required_string(json_opt, "name");
    let mut flag = String::new();
    if let Some(alias) = optional_string(json_opt, "alias") {
        flag = format!("-{},", alias);
    }
    flag = format!("{}--{}", flag, name);

    let mut default_value = Varaint::empty();
    if let Some(value) = json_opt.get("value") {
        let value_name = required_string(value, "valueName");
        let value_required = value
            .get("valueRequired")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if value_required {
            flag = format!("{} <{}>", flag, value_name);
        } else {
            flag = format!("{} [{}]", flag, value_name);
        }
        default_value = value
            .get("defaultValue")
            .map(normalize_json_value)
            .unwrap_or_default();
    }

    let desc = optional_string(json_opt, "desc").unwrap_or_default();
    cmd.options(&flag, &desc, default_value);
}

fn normalize_json_value(value: &Value) -> Varaint {
    match value {
        Value::Null => Varaint::empty(),
        Value::Bool(value) => Varaint::from_bool(*value),
        Value::Number(value) => {
            if let Some(i) = value.as_i64() {
                Varaint::from_int(i)
            } else if let Some(f) = value.as_f64() {
                Varaint::from_float(f)
            } else {
                Varaint::empty()
            }
        }
        Value::String(value) => Varaint::from_string(value.clone()),
        Value::Array(value) => Varaint {
            value: VaraintValue::Array(value.iter().map(normalize_json_value).collect()),
        },
        Value::Object(value) => Varaint {
            value: VaraintValue::Object(
                value
                    .iter()
                    .map(|(key, value)| (key.clone(), normalize_json_value(value)))
                    .collect(),
            ),
        },
    }
}

fn required_string<'a>(value: &'a Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("missing required field {}", key))
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

fn if_el<T>(res: bool, true_val: T, false_val: T) -> T {
    if res { true_val } else { false_val }
}

fn arguments_has(arguments: &[Argument], name: &str) -> bool {
    arguments.iter().any(|arg| arg.name == name)
}

fn options_has(options: &[OptionDef], name: &str) -> bool {
    options.iter().any(|opt| opt.name == name)
}

fn commands_has(commands: &[Box<Command>], name: &str) -> bool {
    commands.iter().any(|cmd| cmd.name == name)
}

fn argument_rows(arguments: &[Argument]) -> Vec<(String, String)> {
    arguments
        .iter()
        .map(|arg| (arg.name.clone(), arg.desc.clone()))
        .collect()
}

fn option_rows(options: &[OptionDef]) -> Vec<(String, String)> {
    let mut rows = vec![];
    for opt in options {
        let mut flag = format!("--{}", opt.name);
        if !opt.alias.is_empty() {
            flag = format!("-{}, {}", opt.alias, flag);
        }
        if !opt.value_name.is_empty() {
            if opt.value_required {
                flag = format!("{} <{}>", flag, opt.value_name);
            } else {
                flag = format!("{} [{}]", flag, opt.value_name);
            }
        }
        rows.push((flag, opt.desc.clone()));
    }
    rows
}

fn command_rows(commands: &[Box<Command>]) -> Vec<(String, String)> {
    let mut rows = vec![];
    for sub in commands {
        let mut name_col = sub.name.clone();
        if sub.has_custom_options() {
            name_col.push_str(" [options]");
        }
        for arg in &sub.arguments {
            if arg.value_required {
                if arg.multi_value {
                    name_col.push_str(&format!(" <{}...>", arg.name));
                } else {
                    name_col.push_str(&format!(" <{}>", arg.name));
                }
            } else if arg.multi_value {
                name_col.push_str(&format!(" [{}...]", arg.name));
            } else {
                name_col.push_str(&format!(" [{}]", arg.name));
            }
        }
        rows.push((name_col, sub.description.clone()));
    }
    rows
}

fn write_rows(b: &mut String, title: &str, rows: Vec<(String, String)>) {
    if rows.is_empty() {
        return;
    }
    let max_len = rows.iter().map(|row| row.0.len()).max().unwrap_or(0);
    b.push_str(&format!("\n{}\n", title));
    for (left, right) in rows {
        b.push_str(&format!("  {:width$}  {}\n", left, right, width = max_len));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn expect_panic(call: impl FnOnce() + std::panic::UnwindSafe) {
        assert!(std::panic::catch_unwind(call).is_err());
    }

    #[test]
    fn new_argument_parses_optional_and_required_multi_value() {
        let arg = new_argument("[name]").expect("parse optional argument");
        assert_eq!(arg.name, "name");
        assert!(!arg.multi_value);
        assert!(!arg.value_required);

        let arg = new_argument("<name...>").expect("parse required multi argument");
        assert_eq!(arg.name, "name");
        assert!(arg.multi_value);
        assert!(arg.value_required);
    }

    #[test]
    fn new_option_parses_bool_long_option() {
        let option = new_option("--f").expect("parse option");
        assert_eq!(option.name, "f");
        assert_eq!(option.alias, "");
        assert_eq!(option.value_name, "");
        assert!(!option.value_required);
    }

    #[test]
    fn new_command_parses_name_and_argument() {
        let cmd = new_command_with_name_and_arg("cmd [arg...]").expect("parse command");
        assert_eq!(cmd.name, "cmd");
        assert!(arguments_has(&cmd.arguments, "arg"));
    }

    #[test]
    fn variant_reports_and_converts_types() {
        let s = Varaint::from_string("hello".to_string());
        let i = Varaint::from_int(42);
        let b = Varaint::from_bool(true);
        let f = Varaint::from_float(2.5);

        assert!(s.is_string());
        assert_eq!(s.to_string(), "hello");
        assert!(i.is_int());
        assert_eq!(i.to_int(), 42);
        assert!(b.is_bool());
        assert!(b.to_bool());
        assert!(f.is_float());
        assert_eq!(f.to_float(), 2.5);
    }

    #[test]
    fn new_registers_help_option() {
        let cmd = new("app");
        let opt = cmd.options.iter().find(|opt| opt.name == "help").unwrap();
        assert_eq!(opt.alias, "h");
    }

    #[test]
    fn version_registers_version_option() {
        let mut cmd = new("app");
        cmd.version("1.0.0");
        let opt = cmd
            .options
            .iter()
            .find(|opt| opt.name == "version")
            .unwrap();
        assert_eq!(opt.alias, "V");
    }

    #[test]
    fn no_version_does_not_register_version_option() {
        let cmd = new("app");
        assert!(!options_has(&cmd.options, "version"));
    }

    #[test]
    fn help_text_contains_usage_arguments_options_and_commands() {
        let mut cmd = new("todo");
        cmd.description("A simple todo CLI")
            .arguments("[filter]", "filter todos", Varaint::empty())
            .options("--all", "show all todos", Varaint::from_bool(false));
        cmd.command("add [todo]", "add a new todo").options(
            "--force",
            "force add",
            Varaint::from_bool(false),
        );
        cmd.command("list", "list todos");

        let help = cmd.help_text();
        for want in [
            "Usage: todo",
            "[options]",
            "[command]",
            "[filter]",
            "A simple todo CLI",
            "Arguments:",
            "filter",
            "Options:",
            "--all",
            "-h, --help",
            "Commands:",
            "add [options] [todo]",
            "list",
        ] {
            assert!(help.contains(want), "helpText missing {want}\n{help}");
        }
        assert!(!help.contains("list [options]"));
    }

    #[test]
    fn child_returns_only_direct_children() {
        let mut app = new("app");
        app.command("add", "add item")
            .command("tag", "tag item")
            .command("create", "create tag");

        assert!(app.child("add").is_some());
        assert!(app.child("tag").is_none());
        assert!(app.child("missing").is_none());
        assert!(app.child("add").unwrap().child("tag").is_some());
    }

    #[test]
    fn parse_bool_option() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("--verbose", "verbose", Varaint::from_bool(false))
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert!(ctx.opt("verbose").to_bool());
            })));

        cmd.parse(&args(&["--verbose"])).expect("parse bool option");
        assert!(called.get());
    }

    #[test]
    fn parse_option_with_value() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options(
            "-o, --output <file>",
            "output file",
            Varaint::from_string("".to_string()),
        )
        .action(Some(Box::new(move |ctx| {
            called_action.set(true);
            assert_eq!(ctx.opt("output").to_string(), "out.txt");
        })));

        cmd.parse(&args(&["--output", "out.txt"]))
            .expect("parse option value");
        assert!(called.get());
    }

    #[test]
    fn parse_option_with_inline_value() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options(
            "-o, --output <file>",
            "output file",
            Varaint::from_string("".to_string()),
        )
        .action(Some(Box::new(move |ctx| {
            called_action.set(true);
            assert_eq!(ctx.opt("output").to_string(), "out.txt");
        })));

        cmd.parse(&args(&["--output=out.txt"]))
            .expect("parse inline option value");
        assert!(called.get());
    }

    #[test]
    fn parse_short_alias() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("-v, --verbose", "verbose", Varaint::from_bool(false))
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert!(ctx.opt("verbose").to_bool());
            })));

        cmd.parse(&args(&["-v"])).expect("parse short alias");
        assert!(called.get());
    }

    #[test]
    fn parse_positional_arg() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.arguments("[name]", "name", Varaint::empty())
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.args()[0].to_string(), "hello");
            })));

        cmd.parse(&args(&["hello"])).expect("parse positional arg");
        assert!(called.get());
    }

    #[test]
    fn parse_sub_command() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut app = new("app");
        app.command("add", "add item")
            .arguments("[item]", "item", Varaint::empty())
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.args()[0].to_string(), "todo1");
            })));

        app.parse(&args(&["add", "todo1"]))
            .expect("parse sub command");
        assert!(called.get());
    }

    #[test]
    fn parse_action_e_returns_error() {
        let mut cmd = new("app");
        cmd.action_e(Box::new(|_ctx| Err("action failed".to_string())));
        assert_eq!(cmd.parse(&args(&[])).unwrap_err(), "action failed");
    }

    #[test]
    fn parse_nil_action_does_not_panic() {
        let mut cmd = new("app");
        cmd.action(None);
        cmd.parse(&args(&[])).expect("nil action should parse");
    }

    #[test]
    fn parse_required_arg_missing() {
        let mut cmd = new("app");
        cmd.arguments("<name>", "name", Varaint::empty());
        assert!(cmd.parse(&args(&[])).is_err());
    }

    #[test]
    fn parse_unknown_option_warns_and_continues() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.action(Some(Box::new(move |_ctx| {
            called_action.set(true);
        })));

        cmd.parse(&args(&["--unknown"]))
            .expect("unknown option should not error in non-strict mode");
        assert!(called.get());
    }

    #[test]
    fn parse_value_type_inference() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("-n, --num <n>", "number", Varaint::from_int(0))
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.opt("num").to_int(), 42);
            })));

        cmd.parse(&args(&["--num", "42"])).expect("parse int value");
        assert!(called.get());
    }

    #[test]
    fn parse_float_value_inference() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("-r, --rate <n>", "rate", Varaint::from_float(0.0))
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.opt("rate").to_float(), 1.5);
            })));

        cmd.parse(&args(&["--rate", "1.5"]))
            .expect("parse float value");
        assert!(called.get());
    }

    #[test]
    fn parse_bool_value_inference() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options(
            "-d, --debug <flag>",
            "debug flag",
            Varaint::from_bool(false),
        )
        .action(Some(Box::new(move |ctx| {
            called_action.set(true);
            assert!(ctx.opt("debug").is_bool());
        })));

        cmd.parse(&args(&["--debug", "true"]))
            .expect("parse bool value");
        assert!(called.get());
    }

    #[test]
    fn parse_multi_alias() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("-v, --verbose", "verbose", Varaint::from_bool(false))
            .options("-d, --debug", "debug", Varaint::from_bool(false))
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert!(ctx.opt("verbose").to_bool());
                assert!(ctx.opt("debug").to_bool());
            })));

        cmd.parse(&args(&["-vd"])).expect("parse multi alias");
        assert!(called.get());
    }

    #[test]
    fn parse_version_and_help_output_return_ok() {
        let mut version_cmd = new("app");
        version_cmd.version("1.2.3");
        version_cmd
            .parse(&args(&["--version"]))
            .expect("version should parse");

        let mut help_cmd = new("app");
        help_cmd.description("test app");
        help_cmd
            .parse(&args(&["--help"]))
            .expect("help should parse");
    }

    #[test]
    fn parse_custom_help_returns_error_and_skips_action() {
        let action_called = Rc::new(Cell::new(false));
        let action_called_fn = Rc::clone(&action_called);
        let mut cmd = new("app");
        cmd.custom_help(Box::new(|_ctx| Err("help failed".to_string())))
            .action(Some(Box::new(move |_ctx| {
                action_called_fn.set(true);
            })));

        assert_eq!(cmd.parse(&args(&["--help"])).unwrap_err(), "help failed");
        assert!(!action_called.get());
    }

    #[test]
    fn parse_missing_required_option_value() {
        let mut cmd = new("app");
        cmd.options("-o, --output <file>", "output", Varaint::empty());
        assert!(cmd.parse(&args(&["--output"])).is_err());
    }

    #[test]
    fn parse_strict_positional_arg() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.arguments("[name]", "name", Varaint::empty())
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.args()[0].to_string(), "bob");
            })));

        cmd.parse_strict(&args(&["bob"]))
            .expect("strict positional arg should parse");
        assert!(called.get());
    }

    #[test]
    fn parse_strict_rejects_unexpected_arg_unknown_option_and_unknown_alias() {
        let mut arg_cmd = new("app");
        arg_cmd.arguments("[name]", "name", Varaint::empty());
        assert!(arg_cmd.parse_strict(&args(&["bob", "extra"])).is_err());

        let mut opt_cmd = new("app");
        assert!(opt_cmd.parse_strict(&args(&["--unknown"])).is_err());

        let mut alias_cmd = new("app");
        assert!(alias_cmd.parse_strict(&args(&["-x"])).is_err());
    }

    #[test]
    fn parse_strict_option_with_positional_arg() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.options("-o, --output <file>", "output file", Varaint::empty())
            .arguments("[name]", "name", Varaint::empty())
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.opt("output").to_string(), "out.txt");
                assert_eq!(ctx.args()[0].to_string(), "bob");
            })));

        cmd.parse_strict(&args(&["--output", "out.txt", "bob"]))
            .expect("strict option and positional arg should parse");
        assert!(called.get());
    }

    #[test]
    fn parse_strict_flag_end_treats_option_as_arg() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new("app");
        cmd.arguments("[name]", "name", Varaint::empty())
            .action(Some(Box::new(move |ctx| {
                called_action.set(true);
                assert_eq!(ctx.args()[0].to_string(), "--unknown");
            })));

        cmd.parse_strict(&args(&["--", "--unknown"]))
            .expect("flag end should parse option as arg");
        assert!(called.get());
    }

    #[test]
    fn parse_strict_help_skips_required_arg_but_rejects_extra_arg() {
        let mut help_cmd = new("app");
        help_cmd.arguments("<name>", "name", Varaint::empty());
        help_cmd
            .parse_strict(&args(&["--help"]))
            .expect("help should skip required arg");

        let mut extra_cmd = new("app");
        assert!(extra_cmd.parse_strict(&args(&["--help", "extra"])).is_err());
    }

    #[test]
    fn new_from_json_builds_command_tree() {
        let mut cmd = new_from_json(
            r#"{
                "name": "todo",
                "version": "1.0.0",
                "description": "todo app",
                "arguments": [{
                    "name": "filter",
                    "desc": "filter todos",
                    "defaultValue": "all",
                    "valueRequired": false,
                    "multiValue": false
                }],
                "options": [{
                    "name": "output",
                    "alias": "o",
                    "desc": "output file",
                    "value": {
                        "valueName": "file",
                        "defaultValue": "stdout",
                        "valueRequired": true
                    }
                }],
                "commands": [{
                    "name": "add",
                    "description": "add todo",
                    "arguments": [{
                        "name": "item",
                        "valueRequired": true,
                        "multiValue": false
                    }]
                }]
            }"#,
        );

        assert_eq!(cmd.name, "todo");
        assert_eq!(cmd.version, "1.0.0");
        assert_eq!(cmd.description, "todo app");
        assert_eq!(cmd.arguments.len(), 1);
        assert_eq!(cmd.arguments[0].name, "filter");
        let opt = cmd.options.iter().find(|opt| opt.name == "output").unwrap();
        assert_eq!(opt.alias, "o");
        assert_eq!(opt.value_name, "file");
        assert!(opt.value_required);

        let child = cmd.child("add").expect("add child exists");
        assert_eq!(child.description, "add todo");
        assert_eq!(child.arguments.len(), 1);
        assert_eq!(child.arguments[0].name, "item");
        assert!(child.arguments[0].value_required);
    }

    #[test]
    fn new_from_json_normalizes_number_defaults_and_applies_argument_default() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new_from_json(
            r#"{
                "name": "app",
                "arguments": [{
                    "name": "count",
                    "defaultValue": 3,
                    "valueRequired": false,
                    "multiValue": false
                }],
                "options": [{
                    "name": "rate",
                    "alias": "r",
                    "value": {
                        "valueName": "n",
                        "defaultValue": 1.5,
                        "valueRequired": false
                    }
                }]
            }"#,
        );

        cmd.action(Some(Box::new(move |ctx| {
            called_action.set(true);
            assert_eq!(ctx.args().len(), 1);
            assert!(ctx.args()[0].is_int());
            assert_eq!(ctx.args()[0].to_int(), 3);
            assert!(ctx.opt("rate").is_float());
            assert_eq!(ctx.opt("rate").to_float(), 1.5);
        })));

        cmd.parse(&args(&["-r"])).expect("parse json command");
        assert!(called.get());
    }

    #[test]
    fn new_from_json_allows_missing_optional_fields() {
        let mut cmd = new_from_json(
            r#"{
                "name": "app",
                "arguments": [{"name": "input"}],
                "options": [{"name": "verbose"}],
                "commands": [{"name": "list"}]
            }"#,
        );

        assert_eq!(cmd.name, "app");
        assert_eq!(cmd.version, "");
        assert_eq!(cmd.description, "");
        assert_eq!(cmd.arguments.len(), 1);
        let arg = &cmd.arguments[0];
        assert_eq!(arg.name, "input");
        assert_eq!(arg.desc, "");
        assert!(arg.default_value.is_empty());
        assert!(!arg.value_required);
        assert!(!arg.multi_value);
        let opt = cmd
            .options
            .iter()
            .find(|opt| opt.name == "verbose")
            .unwrap();
        assert_eq!(opt.alias, "");
        assert_eq!(opt.desc, "");
        assert_eq!(opt.value_name, "");
        assert!(!opt.value_required);
        assert!(opt.default_value.is_empty());
        let child = cmd.child("list").expect("list child exists");
        assert!(child.arguments.is_empty());
        assert!(child.sub_commands.is_empty());
    }

    #[test]
    fn new_from_json_with_empty_collections_keeps_default_help() {
        let cmd = new_from_json(
            r#"{
                "name": "app",
                "arguments": [],
                "options": [],
                "commands": []
            }"#,
        );

        assert!(cmd.arguments.is_empty());
        assert!(cmd.sub_commands.is_empty());
        assert!(options_has(&cmd.options, "help"));
        assert_eq!(cmd.options.len(), 1);
    }

    #[test]
    fn new_from_json_bool_option_with_missing_value() {
        let called = Rc::new(Cell::new(false));
        let called_action = Rc::clone(&called);
        let mut cmd = new_from_json(
            r#"{
                "name": "app",
                "options": [{"name": "verbose", "alias": "v"}]
            }"#,
        );

        cmd.action(Some(Box::new(move |ctx| {
            called_action.set(true);
            assert!(ctx.opt("verbose").is_bool());
            assert!(ctx.opt("verbose").to_bool());
        })));

        cmd.parse_strict(&args(&["-v"]))
            .expect("json bool option should parse");
        assert!(called.get());
    }

    #[test]
    fn new_from_json_panics_on_invalid_json() {
        expect_panic(|| {
            new_from_json(r#"{"name":"#);
        });
    }

    #[test]
    fn new_from_json_panics_when_required_fields_are_missing() {
        for json in [
            r#"{"name":"app","arguments":[{}]}"#,
            r#"{"name":"app","options":[{}]}"#,
            r#"{"name":"app","options":[{"name":"count","value":{"valueRequired":true}}]}"#,
            r#"{"name":"app","commands":[{}]}"#,
        ] {
            expect_panic(|| {
                new_from_json(json);
            });
        }
    }
}
