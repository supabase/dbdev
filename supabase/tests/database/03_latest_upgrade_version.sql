begin;

select plan(4);

insert into app.handle_registry (handle, is_organization) values ('version_test', false);
insert into app.packages (id, handle, partial_name, default_version_struct)
values
    ('dd32f04c-92ef-487d-8656-27e60ee71465', 'version_test', 'fixture', app.text_to_semver('1.0.0')),
    ('1d634e06-7ca9-46da-b643-bb1bb20cf94c', 'version_test', 'other', app.text_to_semver('1.0.0'));

insert into app.package_versions (package_id, version_struct, description_md)
values
    ('dd32f04c-92ef-487d-8656-27e60ee71465', app.text_to_semver('1.0.0'), 'Base release'),
    ('1d634e06-7ca9-46da-b643-bb1bb20cf94c', app.text_to_semver('1.0.0'), 'Other package');

set local role anon;
select is(
    (select latest_version from public.packages where handle = 'version_test' and partial_name = 'fixture'),
    '1.0.0', 'A package without upgrade scripts reports its base version'
);
reset role;

insert into app.package_upgrades (package_id, from_version_struct, to_version_struct)
values
    ('dd32f04c-92ef-487d-8656-27e60ee71465', app.text_to_semver('1.0.0'), app.text_to_semver('2.0.0')),
    ('dd32f04c-92ef-487d-8656-27e60ee71465', app.text_to_semver('2.0.0'), app.text_to_semver('10.0.0'));

set local role service_role;
select results_eq(
    $$ select latest_version, description_md::text, default_version from public.packages where handle = 'version_test' and partial_name = 'fixture' $$,
    $$ values ('10.0.0', 'Base release', '1.0.0') $$,
    'Upgrade targets sort numerically and preserve the description and configured default'
);
select is(
    (select latest_version from public.packages where handle = 'version_test' and partial_name = 'other'),
    '1.0.0', 'An upgrade affects only its own package'
);
reset role;

insert into app.package_versions (package_id, version_struct, description_md)
values ('dd32f04c-92ef-487d-8656-27e60ee71465', app.text_to_semver('11.0.0'), 'New base');

select is(
    (select latest_version from public.packages where handle = 'version_test' and partial_name = 'fixture'),
    '11.0.0', 'A newer base version takes precedence over older upgrades'
);

select * from finish();
rollback;
