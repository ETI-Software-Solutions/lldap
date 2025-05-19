use yew_router::Routable;

#[derive(Routable, Debug, Clone, PartialEq)]
pub enum AppRoute {
    #[at("/lldap/login")]
    Login,
    #[at("/lldap/reset-password/step1")]
    StartResetPassword,
    #[at("/lldap/reset-password/step2/:token")]
    FinishResetPassword { token: String },
    #[at("/lldap/users/create")]
    CreateUser,
    #[at("/lldap/users")]
    ListUsers,
    #[at("/lldap/user/:user_id/password")]
    ChangePassword { user_id: String },
    #[at("/lldap/user/:user_id")]
    UserDetails { user_id: String },
    #[at("/lldap/groups/create")]
    CreateGroup,
    #[at("/lldap/groups")]
    ListGroups,
    #[at("/lldap/group/:group_id")]
    GroupDetails { group_id: i64 },
    #[at("/lldap/user-attributes")]
    ListUserSchema,
    #[at("/lldap/user-attributes/create")]
    CreateUserAttribute,
    #[at("/lldap/group-attributes")]
    ListGroupSchema,
    #[at("/lldap/group-attributes/create")]
    CreateGroupAttribute,
    #[at("/lldap/")]
    Index,
}

pub type Link = yew_router::components::Link<AppRoute>;
pub type Redirect = yew_router::components::Redirect<AppRoute>;
