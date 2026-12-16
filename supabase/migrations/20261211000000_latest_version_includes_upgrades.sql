-- The invoker view also reads upgrade targets for service-role package queries.
grant select (package_id, to_version_struct) on app.package_upgrades to service_role;

create or replace view public.packages with (security_invoker = true) as
    select
        pa.id,
        pa.package_name,
        pa.handle,
        pa.partial_name,
        app.semver_to_text(greatest(
            newest_ver.version_struct,
            (
                select pu.to_version_struct
                from app.package_upgrades pu
                where pu.package_id = pa.id
                order by pu.to_version_struct desc
                limit 1
            )
        )) as latest_version,
        newest_ver.description_md,
        pa.control_description,
        pa.control_requires,
        pa.created_at,
        pa.default_version,
        pa.package_alias
    from
        app.packages pa,
        lateral (
            select *
            from app.package_versions pv
            where pv.package_id = pa.id
            order by pv.version_struct desc
            limit 1
        ) newest_ver;
