#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to fzsd_rm_interfaces__msg__EventData
/// msg for referee system (V1.6.4 0x0101)

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct EventData {
    /// 己方补给站前补血点的占领状态，1 为已占领
    pub supply_station_front: u8,

    /// 己方补给站内部补血点的占领状态，1 为已占领
    pub supply_station_internal: u8,

    /// 己方补给区的占领状态，1 为已占领
    pub supply_zone: u8,

    /// 中心增益点的占领情况，
    /// 0 为未被占领，1 为被己方占领，2 为被对方占领，3 为被双方占领（仅 RMUL 适用）
    pub center_gain_zone: u8,

    /// 己方小能量机关的激活状态，1 为已激活
    pub small_energy: u8,

    /// 己方大能量机关的激活状态，1 为已激活
    pub big_energy: u8,

    /// 己方环形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub circular_highland: u8,

    /// 己方 3 号梯形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub trapezoidal_highland_3: u8,

    /// 己方 4 号梯形高地的占领状态，1 为被己方占领，2 为被对方占领
    pub trapezoidal_highland_4: u8,

    /// 己方基地虚拟护盾的剩余值百分比（四舍五入，保留整数）
    pub base_virtual_shield_remaining: u8,

}

impl EventData {
    /// Constants for the occupation and activation states
    /// Not occupied or not activated
    pub const UNOCCUPIED: u8 = 0;

    /// Occupied or activated by friendly side
    pub const OCCUPIED_FRIEND: u8 = 1;

    /// Occupied or activated by enemy side
    pub const OCCUPIED_ENEMY: u8 = 2;

    /// Occupied or activated by both sides
    pub const OCCUPIED_BOTH: u8 = 3;

}


impl Default for EventData {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::EventData::default())
  }
}

impl rosidl_runtime_rs::Message for EventData {
  type RmwMsg = super::msg::rmw::EventData;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        supply_station_front: msg.supply_station_front,
        supply_station_internal: msg.supply_station_internal,
        supply_zone: msg.supply_zone,
        center_gain_zone: msg.center_gain_zone,
        small_energy: msg.small_energy,
        big_energy: msg.big_energy,
        circular_highland: msg.circular_highland,
        trapezoidal_highland_3: msg.trapezoidal_highland_3,
        trapezoidal_highland_4: msg.trapezoidal_highland_4,
        base_virtual_shield_remaining: msg.base_virtual_shield_remaining,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      supply_station_front: msg.supply_station_front,
      supply_station_internal: msg.supply_station_internal,
      supply_zone: msg.supply_zone,
      center_gain_zone: msg.center_gain_zone,
      small_energy: msg.small_energy,
      big_energy: msg.big_energy,
      circular_highland: msg.circular_highland,
      trapezoidal_highland_3: msg.trapezoidal_highland_3,
      trapezoidal_highland_4: msg.trapezoidal_highland_4,
      base_virtual_shield_remaining: msg.base_virtual_shield_remaining,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      supply_station_front: msg.supply_station_front,
      supply_station_internal: msg.supply_station_internal,
      supply_zone: msg.supply_zone,
      center_gain_zone: msg.center_gain_zone,
      small_energy: msg.small_energy,
      big_energy: msg.big_energy,
      circular_highland: msg.circular_highland,
      trapezoidal_highland_3: msg.trapezoidal_highland_3,
      trapezoidal_highland_4: msg.trapezoidal_highland_4,
      base_virtual_shield_remaining: msg.base_virtual_shield_remaining,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__GameRobotHP
/// msg for all robot hp in referee system (V1.6.4 0x0003)

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameRobotHP {

    // This member is not documented.
    #[allow(missing_docs)]
    pub red_1_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_2_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_3_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_4_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_5_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_7_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_outpost_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub red_base_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_1_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_2_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_3_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_4_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_5_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_7_robot_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_outpost_hp: u16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub blue_base_hp: u16,

}



impl Default for GameRobotHP {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GameRobotHP::default())
  }
}

impl rosidl_runtime_rs::Message for GameRobotHP {
  type RmwMsg = super::msg::rmw::GameRobotHP;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        red_1_robot_hp: msg.red_1_robot_hp,
        red_2_robot_hp: msg.red_2_robot_hp,
        red_3_robot_hp: msg.red_3_robot_hp,
        red_4_robot_hp: msg.red_4_robot_hp,
        red_5_robot_hp: msg.red_5_robot_hp,
        red_7_robot_hp: msg.red_7_robot_hp,
        red_outpost_hp: msg.red_outpost_hp,
        red_base_hp: msg.red_base_hp,
        blue_1_robot_hp: msg.blue_1_robot_hp,
        blue_2_robot_hp: msg.blue_2_robot_hp,
        blue_3_robot_hp: msg.blue_3_robot_hp,
        blue_4_robot_hp: msg.blue_4_robot_hp,
        blue_5_robot_hp: msg.blue_5_robot_hp,
        blue_7_robot_hp: msg.blue_7_robot_hp,
        blue_outpost_hp: msg.blue_outpost_hp,
        blue_base_hp: msg.blue_base_hp,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      red_1_robot_hp: msg.red_1_robot_hp,
      red_2_robot_hp: msg.red_2_robot_hp,
      red_3_robot_hp: msg.red_3_robot_hp,
      red_4_robot_hp: msg.red_4_robot_hp,
      red_5_robot_hp: msg.red_5_robot_hp,
      red_7_robot_hp: msg.red_7_robot_hp,
      red_outpost_hp: msg.red_outpost_hp,
      red_base_hp: msg.red_base_hp,
      blue_1_robot_hp: msg.blue_1_robot_hp,
      blue_2_robot_hp: msg.blue_2_robot_hp,
      blue_3_robot_hp: msg.blue_3_robot_hp,
      blue_4_robot_hp: msg.blue_4_robot_hp,
      blue_5_robot_hp: msg.blue_5_robot_hp,
      blue_7_robot_hp: msg.blue_7_robot_hp,
      blue_outpost_hp: msg.blue_outpost_hp,
      blue_base_hp: msg.blue_base_hp,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      red_1_robot_hp: msg.red_1_robot_hp,
      red_2_robot_hp: msg.red_2_robot_hp,
      red_3_robot_hp: msg.red_3_robot_hp,
      red_4_robot_hp: msg.red_4_robot_hp,
      red_5_robot_hp: msg.red_5_robot_hp,
      red_7_robot_hp: msg.red_7_robot_hp,
      red_outpost_hp: msg.red_outpost_hp,
      red_base_hp: msg.red_base_hp,
      blue_1_robot_hp: msg.blue_1_robot_hp,
      blue_2_robot_hp: msg.blue_2_robot_hp,
      blue_3_robot_hp: msg.blue_3_robot_hp,
      blue_4_robot_hp: msg.blue_4_robot_hp,
      blue_5_robot_hp: msg.blue_5_robot_hp,
      blue_7_robot_hp: msg.blue_7_robot_hp,
      blue_outpost_hp: msg.blue_outpost_hp,
      blue_base_hp: msg.blue_base_hp,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__GameStatus
/// msg for referee system (V1.6.4 0x0001)

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GameStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub game_progress: u8,

    /// seconds
    pub stage_remain_time: i32,

}

impl GameStatus {
    /// constants for game progress
    /// 游戏未开始
    pub const NOT_START: u8 = 0;

    /// 准备阶段（机器人自由控制，禁用裁判系统）
    pub const PREPARATION: u8 = 1;

    /// 裁判系统自检阶段（无法控制机器人，并初始化所有裁判系统数据）
    pub const SELF_CHECKING: u8 = 2;

    /// 5秒倒计时阶段（无法控制机器人，启用裁判系统）
    pub const COUNT_DOWN: u8 = 3;

    /// 运行阶段（机器人自由控制，启用裁判系统）
    pub const RUNNING: u8 = 4;

    /// 游戏结束阶段（无法控制机器人，禁用裁判系统）
    pub const GAME_OVER: u8 = 5;

}


impl Default for GameStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GameStatus::default())
  }
}

impl rosidl_runtime_rs::Message for GameStatus {
  type RmwMsg = super::msg::rmw::GameStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        game_progress: msg.game_progress,
        stage_remain_time: msg.stage_remain_time,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      game_progress: msg.game_progress,
      stage_remain_time: msg.stage_remain_time,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      game_progress: msg.game_progress,
      stage_remain_time: msg.stage_remain_time,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__GroundRobotPosition
/// msg for RFID detection system (V1.6.4 0x020B)

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GroundRobotPosition {

    // This member is not documented.
    #[allow(missing_docs)]
    pub hero_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub hero_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub engineer_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub engineer_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_3_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_3_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_4_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_4_y: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_5_x: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub standard_5_y: f32,

}



impl Default for GroundRobotPosition {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::GroundRobotPosition::default())
  }
}

impl rosidl_runtime_rs::Message for GroundRobotPosition {
  type RmwMsg = super::msg::rmw::GroundRobotPosition;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        hero_x: msg.hero_x,
        hero_y: msg.hero_y,
        engineer_x: msg.engineer_x,
        engineer_y: msg.engineer_y,
        standard_3_x: msg.standard_3_x,
        standard_3_y: msg.standard_3_y,
        standard_4_x: msg.standard_4_x,
        standard_4_y: msg.standard_4_y,
        standard_5_x: msg.standard_5_x,
        standard_5_y: msg.standard_5_y,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      hero_x: msg.hero_x,
      hero_y: msg.hero_y,
      engineer_x: msg.engineer_x,
      engineer_y: msg.engineer_y,
      standard_3_x: msg.standard_3_x,
      standard_3_y: msg.standard_3_y,
      standard_4_x: msg.standard_4_x,
      standard_4_y: msg.standard_4_y,
      standard_5_x: msg.standard_5_x,
      standard_5_y: msg.standard_5_y,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      hero_x: msg.hero_x,
      hero_y: msg.hero_y,
      engineer_x: msg.engineer_x,
      engineer_y: msg.engineer_y,
      standard_3_x: msg.standard_3_x,
      standard_3_y: msg.standard_3_y,
      standard_4_x: msg.standard_4_x,
      standard_4_y: msg.standard_4_y,
      standard_5_x: msg.standard_5_x,
      standard_5_y: msg.standard_5_y,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__RfidStatus
/// msg for RFID detection system (V1.6.4 0x0209)

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RfidStatus {
    /// 己方基地增益点
    pub base_gain_point: bool,

    /// 己方环形高地增益点
    pub circular_highland_gain_point: bool,

    /// 对方环形高地增益点
    pub enemy_circular_highland_gain_point: bool,

    /// 己方 R3/B3 梯形高地增益点
    pub friendly_r3_b3_gain_point: bool,

    /// 对方 R3/B3 梯形高地增益点
    pub enemy_r3_b3_gain_point: bool,

    /// 己方 R4/B4 梯形高地增益点
    pub friendly_r4_b4_gain_point: bool,

    /// 对方 R4/B4 梯形高地增益点
    pub enemy_r4_b4_gain_point: bool,

    /// 己方能量机关激活点
    pub energy_mechanism_gain_point: bool,

    /// 己方飞坡增益点（靠近己方一侧飞坡前）
    pub friendly_fly_ramp_front_gain_point: bool,

    /// 己方飞坡增益点（靠近己方一侧飞坡后）
    pub friendly_fly_ramp_back_gain_point: bool,

    /// 对方飞坡增益点（靠近对方一侧飞坡前）
    pub enemy_fly_ramp_front_gain_point: bool,

    /// 对方飞坡增益点（靠近对方一侧飞坡后）
    pub enemy_fly_ramp_back_gain_point: bool,

    /// 己方前哨站增益点
    pub friendly_outpost_gain_point: bool,

    /// 己方补血点（检测到任一均视为激活）
    pub friendly_healing_point: bool,

    /// 己方哨兵巡逻区
    pub friendly_sentry_patrol_area: bool,

    /// 对方哨兵巡逻区
    pub enemy_sentry_patrol_area: bool,

    /// 己方大资源岛增益点
    pub friendly_big_resource_island: bool,

    /// 对方大资源岛增益点
    pub enemy_big_resource_island: bool,

    /// 己方兑换区
    pub friendly_exchange_area: bool,

    /// 中心增益点 RFID 卡状态（仅 RMUL 适用），1 为已检测到
    pub center_gain_point: bool,

}

impl RfidStatus {
    /// const for RFID status
    /// RFID card not detected
    pub const NOT_DETECTED: bool = false;

    /// RFID card detected
    pub const DETECTED: bool = true;

}


impl Default for RfidStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RfidStatus::default())
  }
}

impl rosidl_runtime_rs::Message for RfidStatus {
  type RmwMsg = super::msg::rmw::RfidStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        base_gain_point: msg.base_gain_point,
        circular_highland_gain_point: msg.circular_highland_gain_point,
        enemy_circular_highland_gain_point: msg.enemy_circular_highland_gain_point,
        friendly_r3_b3_gain_point: msg.friendly_r3_b3_gain_point,
        enemy_r3_b3_gain_point: msg.enemy_r3_b3_gain_point,
        friendly_r4_b4_gain_point: msg.friendly_r4_b4_gain_point,
        enemy_r4_b4_gain_point: msg.enemy_r4_b4_gain_point,
        energy_mechanism_gain_point: msg.energy_mechanism_gain_point,
        friendly_fly_ramp_front_gain_point: msg.friendly_fly_ramp_front_gain_point,
        friendly_fly_ramp_back_gain_point: msg.friendly_fly_ramp_back_gain_point,
        enemy_fly_ramp_front_gain_point: msg.enemy_fly_ramp_front_gain_point,
        enemy_fly_ramp_back_gain_point: msg.enemy_fly_ramp_back_gain_point,
        friendly_outpost_gain_point: msg.friendly_outpost_gain_point,
        friendly_healing_point: msg.friendly_healing_point,
        friendly_sentry_patrol_area: msg.friendly_sentry_patrol_area,
        enemy_sentry_patrol_area: msg.enemy_sentry_patrol_area,
        friendly_big_resource_island: msg.friendly_big_resource_island,
        enemy_big_resource_island: msg.enemy_big_resource_island,
        friendly_exchange_area: msg.friendly_exchange_area,
        center_gain_point: msg.center_gain_point,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      base_gain_point: msg.base_gain_point,
      circular_highland_gain_point: msg.circular_highland_gain_point,
      enemy_circular_highland_gain_point: msg.enemy_circular_highland_gain_point,
      friendly_r3_b3_gain_point: msg.friendly_r3_b3_gain_point,
      enemy_r3_b3_gain_point: msg.enemy_r3_b3_gain_point,
      friendly_r4_b4_gain_point: msg.friendly_r4_b4_gain_point,
      enemy_r4_b4_gain_point: msg.enemy_r4_b4_gain_point,
      energy_mechanism_gain_point: msg.energy_mechanism_gain_point,
      friendly_fly_ramp_front_gain_point: msg.friendly_fly_ramp_front_gain_point,
      friendly_fly_ramp_back_gain_point: msg.friendly_fly_ramp_back_gain_point,
      enemy_fly_ramp_front_gain_point: msg.enemy_fly_ramp_front_gain_point,
      enemy_fly_ramp_back_gain_point: msg.enemy_fly_ramp_back_gain_point,
      friendly_outpost_gain_point: msg.friendly_outpost_gain_point,
      friendly_healing_point: msg.friendly_healing_point,
      friendly_sentry_patrol_area: msg.friendly_sentry_patrol_area,
      enemy_sentry_patrol_area: msg.enemy_sentry_patrol_area,
      friendly_big_resource_island: msg.friendly_big_resource_island,
      enemy_big_resource_island: msg.enemy_big_resource_island,
      friendly_exchange_area: msg.friendly_exchange_area,
      center_gain_point: msg.center_gain_point,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      base_gain_point: msg.base_gain_point,
      circular_highland_gain_point: msg.circular_highland_gain_point,
      enemy_circular_highland_gain_point: msg.enemy_circular_highland_gain_point,
      friendly_r3_b3_gain_point: msg.friendly_r3_b3_gain_point,
      enemy_r3_b3_gain_point: msg.enemy_r3_b3_gain_point,
      friendly_r4_b4_gain_point: msg.friendly_r4_b4_gain_point,
      enemy_r4_b4_gain_point: msg.enemy_r4_b4_gain_point,
      energy_mechanism_gain_point: msg.energy_mechanism_gain_point,
      friendly_fly_ramp_front_gain_point: msg.friendly_fly_ramp_front_gain_point,
      friendly_fly_ramp_back_gain_point: msg.friendly_fly_ramp_back_gain_point,
      enemy_fly_ramp_front_gain_point: msg.enemy_fly_ramp_front_gain_point,
      enemy_fly_ramp_back_gain_point: msg.enemy_fly_ramp_back_gain_point,
      friendly_outpost_gain_point: msg.friendly_outpost_gain_point,
      friendly_healing_point: msg.friendly_healing_point,
      friendly_sentry_patrol_area: msg.friendly_sentry_patrol_area,
      enemy_sentry_patrol_area: msg.enemy_sentry_patrol_area,
      friendly_big_resource_island: msg.friendly_big_resource_island,
      enemy_big_resource_island: msg.enemy_big_resource_island,
      friendly_exchange_area: msg.friendly_exchange_area,
      center_gain_point: msg.center_gain_point,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__RobotStatus
/// msg for referee system

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStatus {
    /// (V1.6.4 0x0201)
    /// 本机器人 ID
    pub robot_id: u8,

    /// 机器人等级
    pub robot_level: u8,

    /// 机器人当前血量
    pub current_hp: u16,

    /// 机器人血量上限
    pub maximum_hp: u16,

    /// 机器人枪口热量每秒冷却值
    pub shooter_barrel_cooling_value: u16,

    /// 机器人枪口热量上限
    pub shooter_barrel_heat_limit: u16,

    /// (V1.6.4 0x0202)
    /// 第 1 个 17mm 发射机构的枪口热量
    pub shooter_17mm_1_barrel_heat: u16,

    /// (V1.6.4 0x0203)
    /// 本机器人位置 x 坐标，单位：m
    pub robot_pos_x: f32,

    /// 本机器人位置 y 坐标，单位：m
    pub robot_pos_y: f32,

    /// 本机器人测速模块的朝向，单位：度。正北为 0 度
    pub robot_pos_angle: f32,

    /// 当扣血原因为装甲模块被弹丸攻击、受撞击、离线或测速模块离线时，
    /// 数值为装甲模块或测速模块的 ID 编号；
    /// 当其他原因导致扣血时，该数值为 0
    pub armor_id: u8,

    /// 血量变化类型
    pub hp_deduction_reason: u8,

    /// (V1.6.4 0x0208)
    /// 17mm 弹丸剩余发射次数
    pub projectile_allowance_17mm_1: u16,

    /// 剩余金币数量
    pub remaining_gold_coin: u16,

}

impl RobotStatus {
    /// (V1.6.4 0x0206)
    /// const for hp deduction reason
    /// 装甲模块被弹丸攻击导致扣血
    pub const ARMOR_HIT: u8 = 0;

    /// 裁判系统重要模块离线导致扣血
    pub const SYSTEM_OFFLINE: u8 = 1;

    /// 射击初速度超限导致扣血
    pub const OVER_SHOOT_SPEED: u8 = 2;

    /// 枪口热量超限导致扣血
    pub const OVER_HEAT: u8 = 3;

    /// 底盘功率超限导致扣血
    pub const OVER_POWER: u8 = 4;

    /// 装甲模块受到撞击导致扣血
    pub const ARMOR_COLLISION: u8 = 5;

}


impl Default for RobotStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotStatus::default())
  }
}

impl rosidl_runtime_rs::Message for RobotStatus {
  type RmwMsg = super::msg::rmw::RobotStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_id: msg.robot_id,
        robot_level: msg.robot_level,
        current_hp: msg.current_hp,
        maximum_hp: msg.maximum_hp,
        shooter_barrel_cooling_value: msg.shooter_barrel_cooling_value,
        shooter_barrel_heat_limit: msg.shooter_barrel_heat_limit,
        shooter_17mm_1_barrel_heat: msg.shooter_17mm_1_barrel_heat,
        robot_pos_x: msg.robot_pos_x,
        robot_pos_y: msg.robot_pos_y,
        robot_pos_angle: msg.robot_pos_angle,
        armor_id: msg.armor_id,
        hp_deduction_reason: msg.hp_deduction_reason,
        projectile_allowance_17mm_1: msg.projectile_allowance_17mm_1,
        remaining_gold_coin: msg.remaining_gold_coin,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      robot_id: msg.robot_id,
      robot_level: msg.robot_level,
      current_hp: msg.current_hp,
      maximum_hp: msg.maximum_hp,
      shooter_barrel_cooling_value: msg.shooter_barrel_cooling_value,
      shooter_barrel_heat_limit: msg.shooter_barrel_heat_limit,
      shooter_17mm_1_barrel_heat: msg.shooter_17mm_1_barrel_heat,
      robot_pos_x: msg.robot_pos_x,
      robot_pos_y: msg.robot_pos_y,
      robot_pos_angle: msg.robot_pos_angle,
      armor_id: msg.armor_id,
      hp_deduction_reason: msg.hp_deduction_reason,
      projectile_allowance_17mm_1: msg.projectile_allowance_17mm_1,
      remaining_gold_coin: msg.remaining_gold_coin,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_id: msg.robot_id,
      robot_level: msg.robot_level,
      current_hp: msg.current_hp,
      maximum_hp: msg.maximum_hp,
      shooter_barrel_cooling_value: msg.shooter_barrel_cooling_value,
      shooter_barrel_heat_limit: msg.shooter_barrel_heat_limit,
      shooter_17mm_1_barrel_heat: msg.shooter_17mm_1_barrel_heat,
      robot_pos_x: msg.robot_pos_x,
      robot_pos_y: msg.robot_pos_y,
      robot_pos_angle: msg.robot_pos_angle,
      armor_id: msg.armor_id,
      hp_deduction_reason: msg.hp_deduction_reason,
      projectile_allowance_17mm_1: msg.projectile_allowance_17mm_1,
      remaining_gold_coin: msg.remaining_gold_coin,
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__Models

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Models {

    // This member is not documented.
    #[allow(missing_docs)]
    pub chassis: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gimbal: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub shoot: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub arm: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub custom_controller: std::string::String,

}



impl Default for Models {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::Models::default())
  }
}

impl rosidl_runtime_rs::Message for Models {
  type RmwMsg = super::msg::rmw::Models;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        chassis: msg.chassis.as_str().into(),
        gimbal: msg.gimbal.as_str().into(),
        shoot: msg.shoot.as_str().into(),
        arm: msg.arm.as_str().into(),
        custom_controller: msg.custom_controller.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        chassis: msg.chassis.as_str().into(),
        gimbal: msg.gimbal.as_str().into(),
        shoot: msg.shoot.as_str().into(),
        arm: msg.arm.as_str().into(),
        custom_controller: msg.custom_controller.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      chassis: msg.chassis.to_string(),
      gimbal: msg.gimbal.to_string(),
      shoot: msg.shoot.to_string(),
      arm: msg.arm.to_string(),
      custom_controller: msg.custom_controller.to_string(),
    }
  }
}


// Corresponds to fzsd_rm_interfaces__msg__RobotStateInfo

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotStateInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,


    // This member is not documented.
    #[allow(missing_docs)]
    pub models: super::msg::Models,

}



impl Default for RobotStateInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotStateInfo::default())
  }
}

impl rosidl_runtime_rs::Message for RobotStateInfo {
  type RmwMsg = super::msg::rmw::RobotStateInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        models: super::msg::Models::into_rmw_message(std::borrow::Cow::Owned(msg.models)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        models: super::msg::Models::into_rmw_message(std::borrow::Cow::Borrowed(&msg.models)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      models: super::msg::Models::from_rmw_message(msg.models),
    }
  }
}


