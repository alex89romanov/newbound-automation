let mut a = DataArray::new();
for r in all_automations() {
    a.push_object(summary(&r));
}
reply_list(a)
