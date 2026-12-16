// The English validation messages of Laravel for Rust 0.3 and the rules that produce them, taken from
// `laravel-rust-http`'s `validation/messages.rs` (MIT, Taylor Otwell and contributors). The most specific templates come first.
pub(super) const TEMPLATES: &[(&str, &[&str])] = &[
    (
        "The :attribute field must only contain single-byte alphanumeric characters and symbols.",
        &["ascii"],
    ),
    (
        "The :attribute field must contain at least one uppercase and one lowercase letter.",
        &["password_mixed_case"],
    ),
    (
        "The :attribute field must only contain letters, numbers, dashes, and underscores.",
        &["alpha_dash"],
    ),
    (
        "The :attribute field must have one of the following extensions: :values.",
        &["extensions"],
    ),
    (
        "The :attribute field must not start with one of the following: :values.",
        &["doesnt_start_with"],
    ),
    (
        "The :attribute field must not end with one of the following: :values.",
        &["doesnt_end_with"],
    ),
    (
        "The :attribute field must be a date before or equal to today.",
        &["today_or_before"],
    ),
    (
        "The :attribute field must not contain any of the following: :values.",
        &["doesnt_contain"],
    ),
    (
        "The :attribute field must be a date after or equal to today.",
        &["today_or_after"],
    ),
    (
        "The :attribute field must start with one of the following: :values.",
        &["starts_with"],
    ),
    (
        "The :attribute field must only contain the following keys: :values.",
        &["allowed_keys"],
    ),
    (
        "The :attribute field must only contain letters and numbers.",
        &["alpha_num"],
    ),
    (
        "The :attribute field is required when none of :values are present.",
        &["required_without_all"],
    ),
    (
        "The :attribute field must end with one of the following: :values.",
        &["ends_with"],
    ),
    (
        "The :attribute field must not be greater than :max characters.",
        &["max_length"],
    ),
    (
        "The :attribute field must not be greater than :max kilobytes.",
        &["max_kilobytes"],
    ),
    (
        "The :attribute field must be a date before or equal to :date.",
        &["before_or_equal"],
    ),
    (
        "The :attribute field must be greater than or equal to :value.",
        &["gte"],
    ),
    (
        "The :attribute field must be a date after or equal to :date.",
        &["after_or_equal"],
    ),
    (
        "The :attribute field must be a valid hexadecimal color.",
        &["hex_color"],
    ),
    (
        "The :attribute field must be present when :values are present.",
        &["present_with_all"],
    ),
    (
        "The :attribute field must be missing when :values are present.",
        &["missing_with_all"],
    ),
    (
        "The :attribute field is required when :values is not present.",
        &["required_without"],
    ),
    (
        "The :attribute field must be present when :values is present.",
        &["present_with"],
    ),
    (
        "The :attribute field must be missing when :values is present.",
        &["missing_with"],
    ),
    (
        "The :attribute field must contain at least one letter.",
        &["password_letters"],
    ),
    (
        "The :attribute field must contain at least one number.",
        &["password_numbers"],
    ),
    (
        "The :attribute field must contain at least one symbol.",
        &["password_symbols"],
    ),
    (
        "The :attribute field must not have more than :max digits.",
        &["max_digits"],
    ),
    (
        "The :attribute field is prohibited when :other is accepted.",
        &["prohibited_if_accepted"],
    ),
    (
        "The :attribute field is prohibited when :other is declined.",
        &["prohibited_if_declined"],
    ),
    (
        "The :attribute field must not be greater than :max bytes.",
        &["max_bytes"],
    ),
    (
        "The :attribute field must be less than or equal to :value.",
        &["lte"],
    ),
    (
        "The :attribute field must not have more than :max items.",
        &["max_items"],
    ),
    (
        "The :attribute field must be a valid email address.",
        &["email"],
    ),
    (
        "The :attribute field must be a valid Base64 string.",
        &["base64"],
    ),
    (
        "The :attribute field is required when :values are present.",
        &["required_with_all"],
    ),
    (
        "The :attribute field prohibits :other from being present.",
        &["prohibits"],
    ),
    (
        "The :attribute field is required when :other is accepted.",
        &["required_if_accepted"],
    ),
    (
        "The :attribute field is required when :other is declined.",
        &["required_if_declined"],
    ),
    (
        "The :attribute field must be at least :min characters.",
        &["min_length"],
    ),
    (
        "The :attribute field must be a valid IPv4 address.",
        &["ipv4"],
    ),
    (
        "The :attribute field must be a valid IPv6 address.",
        &["ipv6"],
    ),
    (
        "The :attribute field is prohibited unless :other is in :values.",
        &["prohibited_unless"],
    ),
    (
        "The :attribute field must be between :min and :max digits.",
        &["digits_between"],
    ),
    (
        "The :attribute field is required when :values is present.",
        &["required_with"],
    ),
    (
        "The :attribute field must be a date before today.",
        &["before_today"],
    ),
    (
        "The :attribute field must be a valid MAC address.",
        &["mac_address"],
    ),
    (
        "The :attribute field must be a valid JSON string.",
        &["json"],
    ),
    (
        "The :attribute field must be present unless :other is :value.",
        &["present_unless"],
    ),
    (
        "The :attribute field must be missing unless :other is :value.",
        &["missing_unless"],
    ),
    (
        "The :attribute field is missing a required value.",
        &["contains"],
    ),
    (
        "The :attribute field confirmation does not match.",
        &["confirmed"],
    ),
    (
        "The :attribute field must be at least :min kilobytes.",
        &["min_kilobytes"],
    ),
    (
        "The :attribute field must be a date after today.",
        &["after_today"],
    ),
    ("The :attribute field must be a valid IP address.", &["ip"]),
    (
        "The :attribute field must have at least :min digits.",
        &["min_digits"],
    ),
    (
        "The :attribute field must be accepted when :other is :value.",
        &["accepted_if"],
    ),
    (
        "The :attribute field must be declined when :other is :value.",
        &["declined_if"],
    ),
    (
        "The :attribute field is required unless :other is in :values.",
        &["required_unless"],
    ),
    (
        "The :attribute field must contain entries for: :values.",
        &["required_keys"],
    ),
    (
        "The :attribute field must be a single character.",
        &["character"],
    ),
    (
        "The :attribute field must not be greater than :max.",
        &["max_value"],
    ),
    (
        "The :attribute field must have :decimal decimal places.",
        &["decimal"],
    ),
    (
        "The :attribute field must only contain letters.",
        &["alpha"],
    ),
    (
        "The :attribute field must be present when :other is :value.",
        &["present_if"],
    ),
    (
        "The :attribute field must be missing when :other is :value.",
        &["missing_if"],
    ),
    (
        "The :attribute field must have at least :min items.",
        &["min_items"],
    ),
    (
        "The :attribute field must be a valid timezone.",
        &["timezone"],
    ),
    (
        "The :attribute field must be a date equal to :date.",
        &["date_equals"],
    ),
    (
        "The :attribute field must be a file of type: :values.",
        &["mimes"],
    ),
    (
        "The :attribute field is prohibited when :other is :value.",
        &["prohibited_if"],
    ),
    ("The :attribute field must be a finite number.", &["finite"]),
    (
        "The :attribute field must be a multiple of :value.",
        &["multiple_of"],
    ),
    (
        "The :attribute field must match the format :format.",
        &["date_format"],
    ),
    (
        "The :attribute field must be a date before :date.",
        &["before"],
    ),
    (
        "The :attribute field and :other must be different.",
        &["different"],
    ),
    ("The :attribute field must be greater than :value.", &["gt"]),
    (
        "The :attribute field must be a date after :date.",
        &["after"],
    ),
    ("The :attribute field has a duplicate value.", &["distinct"]),
    (
        "The :attribute field is required when :other is :value.",
        &["required_if"],
    ),
    (
        "The :attribute field must be between :min and :max.",
        &["between"],
    ),
    ("The :attribute field must be true or false.", &["boolean"]),
    (
        "The :attribute field must be a valid date.",
        &["date", "datetime"],
    ),
    ("The :attribute field must be a valid UUID.", &["uuid"]),
    ("The :attribute field must be a valid ULID.", &["ulid"]),
    ("The :attribute field must be a valid URL.", &["url"]),
    ("The :attribute field must be less than :value.", &["lt"]),
    ("The :attribute field must be an integer.", &["integer"]),
    (
        "The :attribute field must be at least :min.",
        &["min_value"],
    ),
    ("The :attribute field must have a value.", &["filled"]),
    ("The :attribute field must be lowercase.", &["lowercase"]),
    ("The :attribute field must be uppercase.", &["uppercase"]),
    (
        "The :attribute field format is invalid.",
        &["regex", "not_regex"],
    ),
    ("The :attribute field must be accepted.", &["accepted"]),
    ("The :attribute field must be declined.", &["declined"]),
    ("The :attribute field must be a string.", &["string"]),
    ("The :attribute has already been taken.", &["unique"]),
    ("The :attribute field must be an array.", &["array"]),
    ("The :attribute field must be a number.", &["numeric"]),
    ("The :attribute field must be an image.", &["image"]),
    ("The :attribute field must be present.", &["present"]),
    ("The :attribute field must be missing.", &["missing"]),
    ("The :attribute field must be :digits digits.", &["digits"]),
    ("The :attribute field must be a list.", &["list"]),
    ("The password is incorrect.", &["current_password"]),
    ("The :attribute field must be a file.", &["file"]),
    (
        "The selected :attribute is invalid.",
        &["one_of", "not_one_of", "selected", "exists"],
    ),
    ("The :attribute field is prohibited.", &["prohibited"]),
    ("The :attribute field must match :other.", &["same"]),
    ("The :attribute field is required.", &["required"]),
    ("The :attribute field is invalid.", &["invalid"]),
];
