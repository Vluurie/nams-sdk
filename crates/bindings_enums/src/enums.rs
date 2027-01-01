pub mod Hw {
    pub mod Graphics {
        crate :: c_enum ! (EEnlightenCaptureState : u32 {
            EnlightenCaptureCleared = 0x3u32,
            EnlightenCaptureCopied = 0x5u32,
            EnlightenCaptureFinished = 0x7u32,
            EnlightenCaptureReadBackPending = 0x6u32,
            EnlightenCaptureReadyToCopy = 0x4u32,
            EnlightenCaptureRendering = 0x2u32,
            EnlightenCaptureStepping = 0x1u32,
            EnlightenIdle = 0x0u32,
        });
        #[allow(non_upper_case_globals)]
        impl EEnlightenCaptureState {
            #[deprecated(note = "renamed to EnlightenCaptureReadBackPending")]
            pub const EnlightenState6: Self = Self::EnlightenCaptureReadBackPending;
        }
        crate :: c_enum ! (EmListUnlockMode : u32 {
            EM_LIST_UNLOCK_DIE = 0x0u32,
            EM_LIST_UNLOCK_NONE = 0xffffffffu32,
            EM_LIST_UNLOCK_TALK = 0x1u32,
        });
        crate :: c_enum ! (GraphicsShaderType : u32 {
            D3D_SRV_DIMENSION_BUFFEREX = 0x1u32,
            New_Name = 0x0u32,
            R32_TYPELESS = 0x2u32,
        });
        crate :: c_enum ! (eGfxPrimitiveType : u32 {
            PrimControlPointPatch = 0x5u32,
            PrimLineList = 0x1u32,
            PrimLineStrip = 0x2u32,
            PrimPointList = 0x0u32,
            PrimTriangleList = 0x3u32,
            PrimTriangleStrip = 0x4u32,
        });
    }
    pub mod SaveData {
        crate :: c_enum ! (BuddyCombatStyle : u32 {
            Aggressive = 0x3u32,
            Balanced = 0x0u32,
            Cautious = 0x4u32,
            Close_Range = 0x1u32,
            Long_Range = 0x2u32,
            Passive = 0x5u32,
        });
        crate :: c_enum ! (ChipId : u32 {
            AlienCells = 0x24u32,
            AlienHeart = 0x25u32,
            AutoAttack = 0x3bu32,
            AutoChainDamage = 0x8u32,
            AutoCollectItems = 0x2fu32,
            AutoFire = 0x3cu32,
            AutoHeal = 0xcu32,
            AutoProgram = 0x3eu32,
            AutoUseItem = 0x1bu32,
            AutoWeaponSwitch = 0x3fu32,
            Auto_Evade = 0x3du32,
            BulletDetonation = 0x2eu32,
            ChangeAttack = 0x1au32,
            Combust = 0x1fu32,
            ContinousCombo = 0x2du32,
            Counter = 0x18u32,
            CritUp = 0x3u32,
            DamageAbsorb = 0x13u32,
            DamageValues = 0x35u32,
            DeadlyHeal = 0xbu32,
            DeathRattle = 0x26u32,
            DownAttackUp = 0x2u32,
            DropRateUp = 0xfu32,
            Empty = 0xffffffffu32,
            EvadeRangeUp = 0xdu32,
            EvasiveSystem = 0x2cu32,
            ExpGainUp = 0x10u32,
            FastCooldown = 0x5u32,
            HUDControl = 0x37u32,
            HUDEnemyData = 0x29u32,
            HUDExpGauge = 0x33u32,
            HUDFishingSpots = 0x3au32,
            HUDHpGauge = 0x27u32,
            HUDMiniMap = 0x32u32,
            HUDSavePoints = 0x34u32,
            HUDSkillGauge = 0x30u32,
            HUDSoundWaves = 0x28u32,
            HUDTextLog = 0x31u32,
            HUGObjectives = 0x36u32,
            HealDropsUp = 0x22u32,
            HijackBoost = 0x1du32,
            ItemScan = 0x23u32,
            LastStand = 0x12u32,
            MaxHPUp = 0x9u32,
            MeleeDefence = 0x6u32,
            MovingSpeedUp = 0xeu32,
            OSChip = 0x2au32,
            OffensiveHeal = 0xau32,
            Overclock = 0x16u32,
            RangedAttackUp = 0x4u32,
            RangedDefence = 0x7u32,
            Reset = 0x15u32,
            Resilience = 0x17u32,
            ShockWave = 0x11u32,
            Stun = 0x1eu32,
            TauntUp = 0x19u32,
            Vengance = 0x14u32,
            WeaponAttackUp = 0x1u32,
        });
        crate :: c_enum ! (ChipSet : u32 {
            A = 0x0u32,
            B = 0x1u32,
            C = 0x2u32,
        });
        crate :: c_enum ! (EKeyboardAction : u32 {
            KA_AUTO_RUN = 0x4u32,
            KA_CAMERA_DOWN = 0xfu32,
            KA_CAMERA_LEFT = 0x11u32,
            KA_CAMERA_RIGHT = 0x10u32,
            KA_CAMERA_UP = 0xeu32,
            KA_HEAVY_ATTACK = 0x8u32,
            KA_INTERACT = 0x6u32,
            KA_JUMP = 0x5u32,
            KA_LIGHT_ATTACK = 0x7u32,
            KA_LOCK_ON = 0x9u32,
            KA_MOVE_BACK = 0x1u32,
            KA_MOVE_FORWARD = 0x0u32,
            KA_MOVE_LEFT = 0x2u32,
            KA_MOVE_RIGHT = 0x3u32,
            KA_POD_PROGRAM = 0xcu32,
            KA_RESET_CAMERA = 0x15u32,
            KA_SELF_DESTRUCT = 0x12u32,
            KA_SHOOT = 0xau32,
            KA_SHOOT_2 = 0xbu32,
            KA_SHORTCUT_MENU = 0x17u32,
            KA_SYSTEM_MENU = 0x16u32,
            KA_TOGGLE_LIGHT = 0xdu32,
            KA_WALK = 0x13u32,
            KA_WALK_2 = 0x14u32,
        });
        #[allow(non_upper_case_globals)]
        impl EKeyboardAction {
            #[deprecated(note = "renamed to KA_AUTO_RUN")]
            pub const KC_SKILL: Self = Self::KA_AUTO_RUN;
            #[deprecated(note = "renamed to KA_CAMERA_DOWN")]
            pub const KA_SLOT_15: Self = Self::KA_CAMERA_DOWN;
            #[deprecated(note = "renamed to KA_CAMERA_DOWN")]
            pub const KC_LOCKON: Self = Self::KA_CAMERA_DOWN;
            #[deprecated(note = "renamed to KA_CAMERA_LEFT")]
            pub const KA_SLOT_17: Self = Self::KA_CAMERA_LEFT;
            #[deprecated(note = "renamed to KA_CAMERA_RIGHT")]
            pub const KA_SLOT_16: Self = Self::KA_CAMERA_RIGHT;
            #[deprecated(note = "renamed to KA_CAMERA_RIGHT")]
            pub const KC_CAM_RESET: Self = Self::KA_CAMERA_RIGHT;
            #[deprecated(note = "renamed to KA_CAMERA_UP")]
            pub const KA_SLOT_14: Self = Self::KA_CAMERA_UP;
            #[deprecated(note = "renamed to KA_CAMERA_UP")]
            pub const KC_SHORTCUT: Self = Self::KA_CAMERA_UP;
            #[deprecated(note = "renamed to KA_HEAVY_ATTACK")]
            pub const KA_SLOT_8: Self = Self::KA_HEAVY_ATTACK;
            #[deprecated(note = "renamed to KA_HEAVY_ATTACK")]
            pub const KC_WEP_CHANGE: Self = Self::KA_HEAVY_ATTACK;
            #[deprecated(note = "renamed to KA_INTERACT")]
            pub const KA_SLOT_6: Self = Self::KA_INTERACT;
            #[deprecated(note = "renamed to KA_INTERACT")]
            pub const KC_SHOT: Self = Self::KA_INTERACT;
            #[deprecated(note = "renamed to KA_JUMP")]
            pub const KA_SLOT_5: Self = Self::KA_JUMP;
            #[deprecated(note = "renamed to KA_JUMP")]
            pub const KC_EVADE: Self = Self::KA_JUMP;
            #[deprecated(note = "renamed to KA_LIGHT_ATTACK")]
            pub const KA_SLOT_7: Self = Self::KA_LIGHT_ATTACK;
            #[deprecated(note = "renamed to KA_LIGHT_ATTACK")]
            pub const KC_LIGHT: Self = Self::KA_LIGHT_ATTACK;
            #[deprecated(note = "renamed to KA_LOCK_ON")]
            pub const KA_SLOT_9: Self = Self::KA_LOCK_ON;
            #[deprecated(note = "renamed to KA_LOCK_ON")]
            pub const KC_MOVE: Self = Self::KA_LOCK_ON;
            #[deprecated(note = "renamed to KA_MOVE_BACK")]
            pub const KC_HEAVY_ATK: Self = Self::KA_MOVE_BACK;
            #[deprecated(note = "renamed to KA_MOVE_FORWARD")]
            pub const KC_MENU: Self = Self::KA_MOVE_FORWARD;
            #[deprecated(note = "renamed to KA_MOVE_LEFT")]
            pub const KC_SPEED_ATK: Self = Self::KA_MOVE_LEFT;
            #[deprecated(note = "renamed to KA_MOVE_RIGHT")]
            pub const KC_ACTION: Self = Self::KA_MOVE_RIGHT;
            #[deprecated(note = "renamed to KA_POD_PROGRAM")]
            pub const KA_SLOT_12: Self = Self::KA_POD_PROGRAM;
            #[deprecated(note = "renamed to KA_POD_PROGRAM")]
            pub const KC_POD_NEXT: Self = Self::KA_POD_PROGRAM;
            #[deprecated(note = "renamed to KA_SHOOT")]
            pub const KA_SLOT_10: Self = Self::KA_SHOOT;
            #[deprecated(note = "renamed to KA_SHOOT")]
            pub const KC_POD_PREV: Self = Self::KA_SHOOT;
            #[deprecated(note = "renamed to KA_SHOOT_2")]
            pub const KA_SLOT_11: Self = Self::KA_SHOOT_2;
            #[deprecated(note = "renamed to KA_SHOOT_2")]
            pub const KC_USE_ITEM: Self = Self::KA_SHOOT_2;
            #[deprecated(note = "renamed to KA_TOGGLE_LIGHT")]
            pub const KA_LIGHT: Self = Self::KA_TOGGLE_LIGHT;
            #[deprecated(note = "renamed to KA_TOGGLE_LIGHT")]
            pub const KC_JIBAKU: Self = Self::KA_TOGGLE_LIGHT;
            #[deprecated(note = "renamed to KA_WALK_2")]
            pub const KA_SLOT_20: Self = Self::KA_WALK_2;
        }
        crate :: c_enum ! (EPod : u32 {
            POD_A = 0x0u32,
            POD_B = 0x1u32,
            POD_C = 0x2u32,
        });
        crate :: c_enum ! (EPodProgram : u32 {
            Blade = 0x4u32,
            Bomb = 0xfu32,
            Decoy = 0xau32,
            Gravity = 0x13u32,
            Hammer = 0x3u32,
            Laser = 0x1u32,
            M_Shield = 0x6u32,
            Mirage = 0x2u32,
            Missle = 0x16u32,
            None = 0x0u32,
            P_Shield = 0x7u32,
            Repair = 0xcu32,
            Scanner = 0x18u32,
            Slow = 0xbu32,
            Spear = 0x5u32,
            Unknown1 = 0xdu32,
            Unknown2 = 0xeu32,
            Unknown3 = 0x10u32,
            Unknown4 = 0x11u32,
            Unknown5 = 0x12u32,
            Unknown6 = 0x14u32,
            Volt = 0x15u32,
            Wave = 0x8u32,
            Wire = 0x9u32,
        });
        crate :: c_enum ! (EWeapon : u32 {
            Ancient_Overlord = 0x406u32,
            Angels_Folly = 0x668u32,
            Bare_Fist = 0x3e8u32,
            Beastbane = 0x3fcu32,
            Beastcurse = 0x58cu32,
            Beastlord = 0x4c4u32,
            Cruel_Arrogance = 0x5bfu32,
            Cruel_Blood_Oath = 0x4edu32,
            Cruel_Lament = 0x655u32,
            Cruel_Oath = 0x42fu32,
            Cypress_Stick = 0x754u32,
            Demons_Cry = 0x65eu32,
            Dragon_Lance = 0x596u32,
            Emil_Heads = 0x755u32,
            Engine_Blade = 0x753u32,
            Faith = 0x3ebu32,
            Fang_Of_The_Twins = 0x4bdu32,
            Iron_Pipe = 0x3f5u32,
            Iron_Will = 0x4b3u32,
            Machine_Axe = 0x4f6u32,
            Machine_Heads = 0x672u32,
            Machine_Spear = 0x5c8u32,
            Machine_Sword = 0x442u32,
            Phoenix_Dagger = 0x410u32,
            Phoenix_Lance = 0x578u32,
            Phoenix_Sword = 0x4ceu32,
            Spear_Of_The_Usurper = 0x5a0u32,
            Type_3_Blade = 0x4e2u32,
            Type_3_Fists = 0x640u32,
            Type_3_Lance = 0x5b4u32,
            Type_3_Sword = 0x424u32,
            Type_40_Blade = 0x4d8u32,
            Type_40_Fists = 0x64au32,
            Type_40_Lance = 0x5aau32,
            Type_40_Sword = 0x41au32,
            Virtous_Contract = 0x42eu32,
            Virtuos_Dignity = 0x5beu32,
            Virtuos_Grief = 0x654u32,
            Virtuos_Treaty = 0x4ecu32,
            YoRHa_Issue_Blade = 0x438u32,
        });
        crate :: c_enum ! (HairColor : u16 {
            ash = 0x7u16,
            black = 0x1u16,
            blue = 0x4u16,
            brown = 0x2u16,
            golden = 0x8u16,
            green = 0x5u16,
            light_blue = 0xau16,
            light_purple = 0xcu16,
            lime_green = 0xbu16,
            pink = 0x9u16,
            purple = 0x6u16,
            red = 0x3u16,
            white = 0x0u16,
        });
        crate :: c_enum ! (HeadAccessory : u32 {
            AlienMask = 0x7u32,
            BlueRibbon = 0xdu32,
            CamouflageGoggles = 0xeu32,
            LunarTear = 0x1u32,
            MachineMask = 0x4u32,
            PinkRibbon = 0xcu32,
            SandMask = 0x2u32,
            ValveBothEyes = 0xau32,
            ValveHead = 0xbu32,
            ValveLeftEye = 0x8u32,
            ValveRightEye = 0x9u32,
            noAccessory = 0x0u32,
        });
        crate :: c_enum ! (Outfit2B : u32 {
            Armor = 0x2u32,
            ArmorNoHelmet = 0x3u32,
            Default = 0x0u32,
            Revealing = 0x1u32,
        });
        crate :: c_enum ! (PlayerCharacterType : u32 {
            _2B = 0x0u32,
            _9S = 0x1u32,
            A2 = 0x2u32,
            NONE = 0xffffffffu32,
        });
        crate :: c_enum ! (SAVE_WRITE_STATE : u32 {
            CLEANUP = 0x3u32,
            ERROR = 0x2u32,
            INIT = 0x0u32,
            PENDING = 0x1u32,
        });
        crate :: c_enum ! (SaveDataPhaseFlags : u32 {
            NEEDS_PHASE_JUMP = 0x10000000u32,
            SAVED_AT_TRANSPORTER = 0x20000000u32,
        });
        crate :: c_enum ! (SaveLoadStep : u32 {
            SAVELOAD_STEP_AWAIT_IO = 0x1u32,
            SAVELOAD_STEP_AWAIT_SCENE_CLEANUP = 0x2u32,
            SAVELOAD_STEP_IDLE = 0x0u32,
            SAVELOAD_STEP_MEMORY_PREPARED = 0xau32,
        });
        crate :: c_enum ! (SaveLoadingState : u32 {
            BOOT_INIT = 0x7u32,
            COPY_SLOT = 0xbu32,
            FAILED = 0xffffffffu32,
            FAILED_DEVICE = 0xfffffffeu32,
            FORMAT_ALL_SLOTS = 0xcu32,
            LOAD_FILE = 0x4u32,
            NONE = 0x0u32,
            READ_ALL_SLOT_HEADERS = 0xeu32,
            READ_SLOT_HEADERS = 0x2u32,
            REQ_10 = 0xau32,
            REQ_13 = 0xdu32,
            REQ_3 = 0x3u32,
            REQ_8 = 0x8u32,
            WRITE_NEW_GAME_SAVE = 0x6u32,
            WRITE_SAVE = 0x5u32,
            WRITE_SAVE_WITH_FLAG = 0x9u32,
        });
        crate :: c_enum ! (SaveSlot : u32 {
            SAVE_SLOT_0 = 0x0u32,
            SAVE_SLOT_1 = 0x1u32,
            SAVE_SLOT_2 = 0x2u32,
        });
        crate :: c_enum ! (VanillaAccessories : u32 {
            A2_Wig = 0xfu32,
            Adam_Glasses = 0x3u32,
            Alien_Mask = 0x7u32,
            Camouflage_Googles = 0xeu32,
            Carboard_Pod = 0xdu32,
            Emile_Head = 0x6u32,
            Emile_Mask = 0x5u32,
            ExForest_Crown = 0x10u32,
            ExSand_Head = 0x12u32,
            Floral_Decoration = 0x1u32,
            King_Mask = 0x2u32,
            Machine_Head = 0x4u32,
            Matsuda_Mask = 0x11u32,
            None = 0x0u32,
            Ribbon_1 = 0xbu32,
            Ribbon_2 = 0xcu32,
            Sato_Mask = 0x13u32,
            Valve_Head_1 = 0x8u32,
            Valve_Head_2 = 0x9u32,
            Valve_Head_3 = 0xau32,
        });
    }
    pub mod Texture {
        pub mod Request {
            crate :: c_enum ! (D3DViewDimension : u32 {
                VIEW_DIM_1D = 0x2u32,
                VIEW_DIM_2D = 0x3u32,
                VIEW_DIM_3D = 0x4u32,
            });
            crate :: c_enum ! (DxgiFormat : u32 {
                DXGI_FORMAT_A8_UNORM = 0x41u32,
                DXGI_FORMAT_B5G5R5A1_UNORM = 0x56u32,
                DXGI_FORMAT_B5G6R5_UNORM = 0x55u32,
                DXGI_FORMAT_B8G8R8A8_TYPELESS = 0x5au32,
                DXGI_FORMAT_B8G8R8A8_UNORM = 0x57u32,
                DXGI_FORMAT_B8G8R8A8_UNORM_SRGB = 0x5bu32,
                DXGI_FORMAT_B8G8R8X8_TYPELESS = 0x5cu32,
                DXGI_FORMAT_B8G8R8X8_UNORM = 0x58u32,
                DXGI_FORMAT_B8G8R8X8_UNORM_SRGB = 0x5du32,
                DXGI_FORMAT_BC1_TYPELESS = 0x46u32,
                DXGI_FORMAT_BC1_UNORM = 0x47u32,
                DXGI_FORMAT_BC1_UNORM_SRGB = 0x48u32,
                DXGI_FORMAT_BC2_TYPELESS = 0x49u32,
                DXGI_FORMAT_BC2_UNORM = 0x4au32,
                DXGI_FORMAT_BC2_UNORM_SRGB = 0x4bu32,
                DXGI_FORMAT_BC3_TYPELESS = 0x4cu32,
                DXGI_FORMAT_BC3_UNORM = 0x4du32,
                DXGI_FORMAT_BC3_UNORM_SRGB = 0x4eu32,
                DXGI_FORMAT_BC4_SNORM = 0x51u32,
                DXGI_FORMAT_BC4_TYPELESS = 0x4fu32,
                DXGI_FORMAT_BC4_UNORM = 0x50u32,
                DXGI_FORMAT_BC5_SNORM = 0x54u32,
                DXGI_FORMAT_BC5_TYPELESS = 0x52u32,
                DXGI_FORMAT_BC5_UNORM = 0x53u32,
                DXGI_FORMAT_BC6H_SF16 = 0x60u32,
                DXGI_FORMAT_BC6H_TYPELESS = 0x5eu32,
                DXGI_FORMAT_BC6H_UF16 = 0x5fu32,
                DXGI_FORMAT_BC7_TYPELESS = 0x61u32,
                DXGI_FORMAT_BC7_UNORM = 0x62u32,
                DXGI_FORMAT_BC7_UNORM_SRGB = 0x63u32,
                DXGI_FORMAT_D16_UNORM = 0x37u32,
                DXGI_FORMAT_D24_UNORM_S8_UINT = 0x2du32,
                DXGI_FORMAT_D32_FLOAT = 0x28u32,
                DXGI_FORMAT_D32_FLOAT_S8X24_UINT = 0x14u32,
                DXGI_FORMAT_G8R8_G8B8_UNORM = 0x45u32,
                DXGI_FORMAT_R10G10B10A2_TYPELESS = 0x17u32,
                DXGI_FORMAT_R10G10B10A2_UINT = 0x19u32,
                DXGI_FORMAT_R10G10B10A2_UNORM = 0x18u32,
                DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM = 0x59u32,
                DXGI_FORMAT_R11G11B10_FLOAT = 0x1au32,
                DXGI_FORMAT_R16G16B16A16_FLOAT = 0xau32,
                DXGI_FORMAT_R16G16B16A16_SINT = 0xeu32,
                DXGI_FORMAT_R16G16B16A16_SNORM = 0xdu32,
                DXGI_FORMAT_R16G16B16A16_TYPELESS = 0x9u32,
                DXGI_FORMAT_R16G16B16A16_UINT = 0xcu32,
                DXGI_FORMAT_R16G16B16A16_UNORM = 0xbu32,
                DXGI_FORMAT_R16G16_FLOAT = 0x22u32,
                DXGI_FORMAT_R16G16_SINT = 0x26u32,
                DXGI_FORMAT_R16G16_SNORM = 0x25u32,
                DXGI_FORMAT_R16G16_TYPELESS = 0x21u32,
                DXGI_FORMAT_R16G16_UINT = 0x24u32,
                DXGI_FORMAT_R16G16_UNORM = 0x23u32,
                DXGI_FORMAT_R16_FLOAT = 0x36u32,
                DXGI_FORMAT_R16_SINT = 0x3bu32,
                DXGI_FORMAT_R16_SNORM = 0x3au32,
                DXGI_FORMAT_R16_TYPELESS = 0x35u32,
                DXGI_FORMAT_R16_UINT = 0x39u32,
                DXGI_FORMAT_R16_UNORM = 0x38u32,
                DXGI_FORMAT_R1_UNORM = 0x42u32,
                DXGI_FORMAT_R24G8_TYPELESS = 0x2cu32,
                DXGI_FORMAT_R24_UNORM_X8_TYPELESS = 0x2eu32,
                DXGI_FORMAT_R32G32B32A32_FLOAT = 0x2u32,
                DXGI_FORMAT_R32G32B32A32_SINT = 0x4u32,
                DXGI_FORMAT_R32G32B32A32_TYPELESS = 0x1u32,
                DXGI_FORMAT_R32G32B32A32_UINT = 0x3u32,
                DXGI_FORMAT_R32G32B32_FLOAT = 0x6u32,
                DXGI_FORMAT_R32G32B32_SINT = 0x8u32,
                DXGI_FORMAT_R32G32B32_TYPELESS = 0x5u32,
                DXGI_FORMAT_R32G32B32_UINT = 0x7u32,
                DXGI_FORMAT_R32G32_FLOAT = 0x10u32,
                DXGI_FORMAT_R32G32_SINT = 0x12u32,
                DXGI_FORMAT_R32G32_TYPELESS = 0xfu32,
                DXGI_FORMAT_R32G32_UINT = 0x11u32,
                DXGI_FORMAT_R32G8X24_TYPELESS = 0x13u32,
                DXGI_FORMAT_R32_FLOAT = 0x29u32,
                DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS = 0x15u32,
                DXGI_FORMAT_R32_SINT = 0x2bu32,
                DXGI_FORMAT_R32_TYPELESS = 0x27u32,
                DXGI_FORMAT_R32_UINT = 0x2au32,
                DXGI_FORMAT_R8G8B8A8_SINT = 0x20u32,
                DXGI_FORMAT_R8G8B8A8_SNORM = 0x1fu32,
                DXGI_FORMAT_R8G8B8A8_TYPELESS = 0x1bu32,
                DXGI_FORMAT_R8G8B8A8_UINT = 0x1eu32,
                DXGI_FORMAT_R8G8B8A8_UNORM = 0x1cu32,
                DXGI_FORMAT_R8G8B8A8_UNORM_SRGB = 0x1du32,
                DXGI_FORMAT_R8G8_B8G8_UNORM = 0x44u32,
                DXGI_FORMAT_R8G8_SINT = 0x34u32,
                DXGI_FORMAT_R8G8_SNORM = 0x33u32,
                DXGI_FORMAT_R8G8_TYPELESS = 0x30u32,
                DXGI_FORMAT_R8G8_UINT = 0x32u32,
                DXGI_FORMAT_R8G8_UNORM = 0x31u32,
                DXGI_FORMAT_R8_SINT = 0x40u32,
                DXGI_FORMAT_R8_SNORM = 0x3fu32,
                DXGI_FORMAT_R8_TYPELESS = 0x3cu32,
                DXGI_FORMAT_R8_UINT = 0x3eu32,
                DXGI_FORMAT_R8_UNORM = 0x3du32,
                DXGI_FORMAT_R9G9B9E5_SHAREDEXP = 0x43u32,
                DXGI_FORMAT_UNKNOWN = 0x0u32,
                DXGI_FORMAT_X24_TYPELESS_G8_UINT = 0x2fu32,
                DXGI_FORMAT_X32_TYPELESS_G8X24_UINT = 0x16u32,
            });
            crate :: c_enum ! (NierBitsPerPixelClass : u32 {
                BPP_1 = 0x1u32,
                BPP_128 = 0x80u32,
                BPP_16 = 0x10u32,
                BPP_32 = 0x20u32,
                BPP_4 = 0x4u32,
                BPP_64 = 0x40u32,
                BPP_8 = 0x8u32,
                BPP_96 = 0x60u32,
                BPP_UNSUPPORTED = 0x0u32,
            });
            crate :: c_enum ! (NierFormatCategory : u32 {
                NFC_A8 = 0x5u32,
                NFC_BC1 = 0x2u32,
                NFC_BC2 = 0x3u32,
                NFC_BC3 = 0x4u32,
                NFC_DEFAULT = 0x0u32,
                NFC_DEPTH = 0x8u32,
                NFC_R11G11B10F = 0xbu32,
                NFC_R16F = 0xeu32,
                NFC_R32F = 0x6u32,
                NFC_R8 = 0xdu32,
                NFC_RG16F = 0x7u32,
                NFC_RG32F = 0xau32,
                NFC_RGBA16F = 0x9u32,
                NFC_RGBA32F = 0xcu32,
                NFC_RGBA8 = 0x1u32,
            });
        }
        crate :: c_enum ! (WTBFlags : u32 {
            _1BIT_ALPHA = 0x10000000u32,
            ALPHA = 0x20000000u32,
            CUBE = 0x80000000u32,
            DUMMY = 0x3u32,
        });
    }
    pub mod Scene {
        crate :: c_enum ! (SceneUIType : u32 {
            ENDINGS = 0x9u32,
            ENDROLL_DLC = 0x1u32,
            GAMEPLAY = 0x2u32,
            NONE = 0x0u32,
            PAUSE = 0x3u32,
            SHOP = 0x4u32,
            SIGNIN = 0x6u32,
            TITLE_PLAYBACK = 0x8u32,
            UNKNOWN_0x5 = 0x5u32,
            UNKNOWN_0x7 = 0x7u32,
        });
    }
    pub mod rofs {
        crate :: c_enum ! (RofsFileStatus : u32 {
            COMPLETE = 0x3u32,
            ERROR = 0x6u32,
            IDLE = 0x0u32,
            OPENED = 0x1u32,
            READING = 0x2u32,
            STOPPED = 0x5u32,
            STOPPING = 0x4u32,
        });
    }
    crate :: c_enum ! (ActEventType : u32 {
        Access = 0x28u32,
        CorpseRetrieval = 0x1eu32,
        Em0110Catch = 0xau32,
        Em5000Catch09d0 = 0x3u32,
        Em5000Catch09d1 = 0x4u32,
        Em5000Catch09d3 = 0x5u32,
        Em5000KnockBack = 0x0u32,
        EventKill = 0x14u32,
        Fishing = 0x3du32,
        FlightUnit = 0x2au32,
        ForceBreakFree = 0x33u32,
        Interact = 0x3cu32,
        JumpOnAnimal = 0x32u32,
        KillPlayer = 0x2u32,
        KnockBack = 0x1u32,
        Talk = 0x3eu32,
    });
    crate :: c_enum ! (CamFlagsMaybe : u32 {
        BIT_17_DISABLED_EFFECTS_MAYBE = 0x10000u32,
        BIT_32 = 0x80000000u32,
    });
    crate :: c_enum ! (CameraRelFlag4 : u32 {
        BIT_10 = 0x200u32,
        BIT_28 = 0x8000000u32,
        BIT_32_PAUSES_GAME = 0x80000000u32,
    });
    crate :: c_enum ! (ExtType : u32 {
        DAT = 0x0u32,
        DTT = 0x1u32,
    });
    crate :: c_enum ! (FILTER_MODE : u32 {
        FILTER_MODE_EVENT___ = 0x3u32,
        FILTER_MODE_NORMAL__ = 0x1u32,
    });
    crate :: c_enum ! (FootstepType : u32 {
        FOOTSTEP_LAND_ = 0x2u32,
        FOOTSTEP_RUN_ = 0x1u32,
        FOOTSTEP_WALK_ = 0x0u32,
    });
    crate :: c_enum ! (FsBinderKind : u32 {
        CRIFSBINDER_KIND_CPK = 0x2u32,
        CRIFSBINDER_KIND_DIRECTORY = 0x1u32,
        CRIFSBINDER_KIND_FILE = 0x3u32,
        CRIFSBINDER_KIND_FILES = 0x4u32,
        CRIFSBINDER_KIND_FILE_SECTION = 0x5u32,
        CRIFSBINDER_KIND_NONE = 0x0u32,
        CRIFSBINDER_KIND_SYSTEM = 0x6u32,
    });
    crate :: c_enum ! (GlobalStaFlags1 : u32 {
        BIT_28_PICTUREBOOK_PLAY = 0x8000000u32,
        BIT_31 = 0x40000000u32,
    });
    crate :: c_enum ! (EMemDeviceType : u32 {
        MEM_DEVICE_BUFFER = 0x1u32,
        MEM_DEVICE_GPU_RW_BUFFER = 0x3u32,
        MEM_DEVICE_INVALID = 0xffffffffu32,
        MEM_DEVICE_UNKNOWN_2 = 0x2u32,
        MEM_DEVICE_VRAM = 0x4u32,
        MEM_DEVICE_WORK = 0x0u32,
    });
    crate :: c_enum ! (KeyBits00_1F : u32 {
        KEY_BACKSPACE = 0x800000u32,
        KEY_ENTER = 0x200000u32,
        KEY_TAB = 0x400000u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyBits20_3F : u32 {
        KEY_0 = 0x8000u32,
        KEY_1 = 0x4000u32,
        KEY_2 = 0x2000u32,
        KEY_3 = 0x1000u32,
        KEY_4 = 0x800u32,
        KEY_5 = 0x400u32,
        KEY_6 = 0x200u32,
        KEY_7 = 0x100u32,
        KEY_8 = 0x80u32,
        KEY_9 = 0x40u32,
        KEY_APOSTROPHE = 0x1000000u32,
        KEY_COLON = 0x20u32,
        KEY_COMMA = 0x80000u32,
        KEY_EQUALS = 0x4u32,
        KEY_MINUS = 0x40000u32,
        KEY_PERIOD = 0x20000u32,
        KEY_SEMICOLON = 0x10u32,
        KEY_SLASH = 0x10000u32,
        KEY_SPACE = 0x80000000u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyBits40_5F : u32 {
        KEY_A = 0x40000000u32,
        KEY_AT = 0x80000000u32,
        KEY_B = 0x20000000u32,
        KEY_C = 0x10000000u32,
        KEY_CIRCUMFLEX = 0x2u32,
        KEY_D = 0x8000000u32,
        KEY_E = 0x4000000u32,
        KEY_F = 0x2000000u32,
        KEY_G = 0x1000000u32,
        KEY_H = 0x800000u32,
        KEY_I = 0x400000u32,
        KEY_J = 0x200000u32,
        KEY_K = 0x100000u32,
        KEY_L = 0x80000u32,
        KEY_LBRACKET = 0x10u32,
        KEY_M = 0x40000u32,
        KEY_N = 0x20000u32,
        KEY_O = 0x10000u32,
        KEY_P = 0x8000u32,
        KEY_Q = 0x4000u32,
        KEY_R = 0x2000u32,
        KEY_RBRACKET = 0x4u32,
        KEY_S = 0x1000u32,
        KEY_T = 0x800u32,
        KEY_U = 0x400u32,
        KEY_V = 0x200u32,
        KEY_W = 0x100u32,
        KEY_X = 0x80u32,
        KEY_Y = 0x40u32,
        KEY_YEN = 0x8u32,
        KEY_Z = 0x20u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyBits60_7F : u32 {
        KEY_GRAVE = 0x80000000u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyBits80_9F : u32 {
        KEY_CAPS_LOCK = 0x8000u32,
        KEY_DELETE = 0x1000u32,
        KEY_DOWN = 0x80000u32,
        KEY_END = 0x400u32,
        KEY_ESCAPE = 0x4000u32,
        KEY_F1 = 0x80000000u32,
        KEY_F10 = 0x400000u32,
        KEY_F11 = 0x200000u32,
        KEY_F12 = 0x100000u32,
        KEY_F2 = 0x40000000u32,
        KEY_F3 = 0x20000000u32,
        KEY_F4 = 0x10000000u32,
        KEY_F5 = 0x8000000u32,
        KEY_F6 = 0x4000000u32,
        KEY_F7 = 0x2000000u32,
        KEY_F8 = 0x1000000u32,
        KEY_F9 = 0x800000u32,
        KEY_HOME = 0x800u32,
        KEY_INSERT = 0x2000u32,
        KEY_LALT = 0x4u32,
        KEY_LCTRL = 0x10u32,
        KEY_LEFT = 0x40000u32,
        KEY_LSHIFT = 0x1u32,
        KEY_PAGE_DOWN = 0x100u32,
        KEY_PAGE_UP = 0x200u32,
        KEY_PAUSE = 0x20u32,
        KEY_PRINT_SCREEN = 0x80u32,
        KEY_RALT = 0x2u32,
        KEY_RCTRL = 0x8u32,
        KEY_RIGHT = 0x20000u32,
        KEY_SCROLL_LOCK = 0x40u32,
        KEY_UP = 0x10000u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyBitsA0_BF : u32 {
        KEY_APPS = 0x10000000u32,
        KEY_BACKSLASH = 0x8000000u32,
        KEY_LWIN = 0x40000000u32,
        KEY_MOUSE_LEFT = 0x200u32,
        KEY_MOUSE_MIDDLE = 0x80u32,
        KEY_MOUSE_RIGHT = 0x100u32,
        KEY_NUMPAD_0 = 0x2000000u32,
        KEY_NUMPAD_1 = 0x1000000u32,
        KEY_NUMPAD_2 = 0x800000u32,
        KEY_NUMPAD_3 = 0x400000u32,
        KEY_NUMPAD_4 = 0x200000u32,
        KEY_NUMPAD_5 = 0x100000u32,
        KEY_NUMPAD_6 = 0x80000u32,
        KEY_NUMPAD_7 = 0x40000u32,
        KEY_NUMPAD_8 = 0x20000u32,
        KEY_NUMPAD_9 = 0x10000u32,
        KEY_NUMPAD_ADD = 0x8000u32,
        KEY_NUMPAD_DECIMAL = 0x2000u32,
        KEY_NUMPAD_DIVIDE = 0x1000u32,
        KEY_NUMPAD_ENTER = 0x400u32,
        KEY_NUMPAD_MULTIPLY = 0x800u32,
        KEY_NUMPAD_SUBTRACT = 0x4000u32,
        KEY_NUM_LOCK = 0x4000000u32,
        KEY_RSHIFT = 0x80000000u32,
        KEY_RWIN = 0x20000000u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (KeyCode : u32 {
        KEY_0 = 0x30u32,
        KEY_1 = 0x31u32,
        KEY_2 = 0x32u32,
        KEY_3 = 0x33u32,
        KEY_4 = 0x34u32,
        KEY_5 = 0x35u32,
        KEY_6 = 0x36u32,
        KEY_7 = 0x37u32,
        KEY_8 = 0x38u32,
        KEY_9 = 0x39u32,
        KEY_A = 0x41u32,
        KEY_APOSTROPHE = 0x27u32,
        KEY_APPS = 0xa3u32,
        KEY_AT = 0x40u32,
        KEY_B = 0x42u32,
        KEY_BACKSLASH = 0xa4u32,
        KEY_BACKSPACE = 0x8u32,
        KEY_C = 0x43u32,
        KEY_CAPS_LOCK = 0x90u32,
        KEY_CIRCUMFLEX = 0x5eu32,
        KEY_COLON = 0x3au32,
        KEY_COMMA = 0x2cu32,
        KEY_D = 0x44u32,
        KEY_DELETE = 0x93u32,
        KEY_DOWN = 0x8cu32,
        KEY_E = 0x45u32,
        KEY_END = 0x95u32,
        KEY_ENTER = 0xau32,
        KEY_EQUALS = 0x3du32,
        KEY_ESCAPE = 0x91u32,
        KEY_F = 0x46u32,
        KEY_F1 = 0x80u32,
        KEY_F10 = 0x89u32,
        KEY_F11 = 0x8au32,
        KEY_F12 = 0x8bu32,
        KEY_F2 = 0x81u32,
        KEY_F3 = 0x82u32,
        KEY_F4 = 0x83u32,
        KEY_F5 = 0x84u32,
        KEY_F6 = 0x85u32,
        KEY_F7 = 0x86u32,
        KEY_F8 = 0x87u32,
        KEY_F9 = 0x88u32,
        KEY_G = 0x47u32,
        KEY_GRAVE = 0x60u32,
        KEY_H = 0x48u32,
        KEY_HOME = 0x94u32,
        KEY_I = 0x49u32,
        KEY_INSERT = 0x92u32,
        KEY_J = 0x4au32,
        KEY_K = 0x4bu32,
        KEY_L = 0x4cu32,
        KEY_LALT = 0x9du32,
        KEY_LBRACKET = 0x5bu32,
        KEY_LCTRL = 0x9bu32,
        KEY_LEFT = 0x8du32,
        KEY_LSHIFT = 0x9fu32,
        KEY_LWIN = 0xa1u32,
        KEY_M = 0x4du32,
        KEY_MINUS = 0x2du32,
        KEY_MOUSE_LEFT = 0xb6u32,
        KEY_MOUSE_MIDDLE = 0xb8u32,
        KEY_MOUSE_RIGHT = 0xb7u32,
        KEY_N = 0x4eu32,
        KEY_NONE = 0xbau32,
        KEY_NUMPAD_0 = 0xa6u32,
        KEY_NUMPAD_1 = 0xa7u32,
        KEY_NUMPAD_2 = 0xa8u32,
        KEY_NUMPAD_3 = 0xa9u32,
        KEY_NUMPAD_4 = 0xaau32,
        KEY_NUMPAD_5 = 0xabu32,
        KEY_NUMPAD_6 = 0xacu32,
        KEY_NUMPAD_7 = 0xadu32,
        KEY_NUMPAD_8 = 0xaeu32,
        KEY_NUMPAD_9 = 0xafu32,
        KEY_NUMPAD_ADD = 0xb0u32,
        KEY_NUMPAD_DECIMAL = 0xb2u32,
        KEY_NUMPAD_DIVIDE = 0xb3u32,
        KEY_NUMPAD_ENTER = 0xb5u32,
        KEY_NUMPAD_MULTIPLY = 0xb4u32,
        KEY_NUMPAD_SUBTRACT = 0xb1u32,
        KEY_NUM_LOCK = 0xa5u32,
        KEY_O = 0x4fu32,
        KEY_P = 0x50u32,
        KEY_PAGE_DOWN = 0x97u32,
        KEY_PAGE_UP = 0x96u32,
        KEY_PAUSE = 0x9au32,
        KEY_PERIOD = 0x2eu32,
        KEY_PRINT_SCREEN = 0x98u32,
        KEY_Q = 0x51u32,
        KEY_R = 0x52u32,
        KEY_RALT = 0x9eu32,
        KEY_RBRACKET = 0x5du32,
        KEY_RCTRL = 0x9cu32,
        KEY_RIGHT = 0x8eu32,
        KEY_RSHIFT = 0xa0u32,
        KEY_RWIN = 0xa2u32,
        KEY_S = 0x53u32,
        KEY_SCROLL_LOCK = 0x99u32,
        KEY_SEMICOLON = 0x3bu32,
        KEY_SLASH = 0x2fu32,
        KEY_SPACE = 0x20u32,
        KEY_T = 0x54u32,
        KEY_TAB = 0x9u32,
        KEY_U = 0x55u32,
        KEY_UP = 0x8fu32,
        KEY_V = 0x56u32,
        KEY_W = 0x57u32,
        KEY_X = 0x58u32,
        KEY_Y = 0x59u32,
        KEY_YEN = 0x5cu32,
        KEY_Z = 0x5au32,
    });
    crate :: c_enum ! (MovieControlFlags : u32 {
        PAUSE = 0x2u32,
        PLAY = 0x1u32,
        STOP = 0x4u32,
    });
    crate :: c_enum ! (MovieCreateFlags : u32 {
        ENABLE_METADATA = 0x40000000u32,
        HOLD_LAST_FRAME = 0x2u32,
        LOOP = 0x8u32,
        MANUAL_START = 0x1u32,
        SKIP_CONCURRENT_LIMIT = 0x10u32,
        USE_RESERVED_SLOT = 0x1000u32,
        USE_YUV = 0x4u32,
        USE_YUV_ALT = 0x80000000u32,
    });
    crate :: c_enum ! (MovieDecoderFlags : u32 {
        HAS_AUDIO = 0x80u32,
        HAS_PREV_FRAME = 0x100u32,
        HOLD_LAST_FRAME = 0x10u32,
        INITIALIZED = 0x1u32,
        IS_PAUSED = 0x8u32,
        SEEK_PENDING = 0x20u32,
        STOP_REQUESTED = 0x4u32,
        USE_YUV = 0x40u32,
    });
    crate :: c_enum ! (MovieDecoderState : u32 {
        DECODING_HEADER = 0x3u32,
        IDLE = 0x0u32,
        LOADING_FILE = 0x2u32,
        OPENING = 0x1u32,
        PLAYEND = 0x7u32,
        PLAYING = 0x6u32,
        PREPARING = 0x4u32,
        READY = 0x5u32,
        SEEKING = 0x8u32,
        STOPPING = 0x9u32,
    });
    crate :: c_enum ! (MovieSourceMode : u32 {
        ASYNC_READ_MEMORY = 0x2u32,
        MEMORY_BUFFER = 0x3u32,
        STREAM_FILE = 0x1u32,
    });
    crate :: c_enum ! (MovieStatusState : u32 {
        IDLE = 0x0u32,
        LOADING = 0x1u32,
        PLAYEND = 0x4u32,
        PLAYING = 0x3u32,
        READY = 0x2u32,
        STOPPING = 0x5u32,
    });
    crate :: c_enum ! (OtPrimType : u8 {
        Begin = 0x0u8,
        Draw = 0x1u8,
        End = 0x2u8,
    });
    crate :: c_enum ! (SaveFlags : u32 {
        DEBUG_CHEATS_ENABLED = 0x8000000u32,
    });
    crate :: c_enum ! (SoundSourceType : u32 {
        SOUND_SOURCE_NPC_ = 0x1u32,
        SOUND_SOURCE_OTHER_ = 0x2u32,
        SOUND_SOURCE_PLAYER_ = 0x0u32,
    });
    crate :: c_enum ! (TaskState : u32 {
        TASK_FREE = 0x0u32,
        TASK_KILLING = 0x5u32,
        TASK_RUNNING = 0x4u32,
        TASK_STARTING = 0x1u32,
        TASK_TRANSFERRING = 0x2u32,
        TASK_WAITING = 0x3u32,
    });
    crate :: c_enum ! (ThreadPriority : u32 {
        THREAD_ABOVE_NORMAL = 0x1u32,
        THREAD_BELOW_NORMAL = 0x3u32,
        THREAD_NORMAL = 0x2u32,
        THREAD_TIME_CRITICAL = 0x0u32,
    });
    crate :: c_enum ! (WinFocusFlags : u32 {
        WIN_FOCUS_CLOSE_REQUESTED = 0x1u32,
        WIN_FOCUS_MINIMIZED = 0x4u32,
        WIN_FOCUS_NONE = 0x0u32,
        WIN_FOCUS_STEAM_OVERLAY = 0x20u32,
        WIN_FOCUS_WINDOW_INACTIVE = 0x2u32,
    });
    crate :: c_enum ! (eDisplayMode : u32 {
        DISPLAY_MODE_BORDERLESS = 0x2u32,
        DISPLAY_MODE_FULLSCREEN = 0x0u32,
        DISPLAY_MODE_WINDOWED = 0x1u32,
    });
}
pub mod app {
    pub mod wwise {
        crate :: c_enum ! (AKRESULT : u32 {
            AK_AlreadyConnected = 0x5u32,
            AK_Fail = 0x2u32,
            AK_FileNotFound = 0x42u32,
            AK_InsufficientMemory = 0xeu32,
            AK_InvalidFile = 0x7u32,
            AK_InvalidParameter = 0x1fu32,
            AK_NotCompatible = 0x4u32,
            AK_NotImplemented = 0x0u32,
            AK_PartialSuccess = 0x3u32,
            AK_Success = 0x1u32,
        });
    }
    pub mod Enums {
        crate :: c_enum ! (AnimationState : u32 {
            _Taunt_A2 = 0x14u32,
            _2BDefenceState = 0xbcu32,
            _9SMoveTo2B = 0xbbu32,
            _9SRuinedCityWarp = 0xbeu32,
            _9sRun = 0x64u32,
            A2TiredMaybe = 0xb7u32,
            After_Fall_Recovery = 0x8u32,
            Air_Spin = 0x9u32,
            Backflip_ = 0xdu32,
            BedSit = 0x6du32,
            BunkerEvent = 0x65u32,
            Dash = 0x12u32,
            Death_End = 0x36u32,
            Death_Init = 0x35u32,
            Death_Other_1 = 0x91u32,
            Death_Other_2 = 0xc9u32,
            DieMove = 0xacu32,
            Dodge_Roll = 0x11u32,
            DownEmp = 0xc8u32,
            Electrocuted = 0x16u32,
            Em0030Spin = 0x68u32,
            Em5000Catch09d0 = 0x60u32,
            Em5000Catch09d1 = 0x61u32,
            Em5000Catch09d3 = 0x62u32,
            Em5000Vanish = 0x3f8u32,
            EventConnectPuidState = 0xc0u32,
            Fall = 0x6u32,
            FirstCustomState = 0xd4u32,
            Fishing = 0x41u32,
            Flight_Unit = 0x26u32,
            Flight_Unit_Bugged = 0x27u32,
            Flying_Mech_Mode = 0x5eu32,
            Get_Up_Backflip = 0xcu32,
            GoAwayPuidState = 0x9au32,
            Hacking_Mode = 0x46u32,
            High_Fall = 0x4u32,
            High_Fall2 = 0x7u32,
            Jump = 0x5u32,
            JumpOnAnimal = 0x48u32,
            Kick = 0x69u32,
            Land = 0xbu32,
            Land_Mechs = 0x5fu32,
            LaserKillState = 0x98u32,
            LastState = 0xd3u32,
            LeavingTransporter = 0xbfu32,
            Lie_In_Bed = 0x6bu32,
            Lift_Up_Fall = 0x33u32,
            Light_Attack_ = 0x10u32,
            Lying_Down = 0xfu32,
            Mirage = 0xa7u32,
            MisslePodProgram = 0xaau32,
            NPCShooting = 0x9du32,
            Neutral = 0x0u32,
            Open_Door = 0x66u32,
            Parry_thing = 0x15u32,
            Perfect_Evade = 0x13u32,
            Pervert_2B = 0x20u32,
            Pick_Up_Item = 0x1fu32,
            Pick_Up_Item_2 = 0x21u32,
            PodMoveMode = 0xc5u32,
            Pod_Fire_Rocket = 0x24u32,
            Pod_Swing = 0x25u32,
            Push_Back_Fall = 0x2eu32,
            Push_Back_Hard = 0x2du32,
            Push_Back_Medium_ = 0x2cu32,
            Push_Back_Weak_ = 0x2au32,
            Push_Back_Weak_2 = 0x2bu32,
            Push_Box = 0x30u32,
            R_CLOSING = 0xc1c056e4u32,
            R_OPENING = 0x9ab76993u32,
            Race = 0x63u32,
            Really_Powerful_Kick_2B = 0x1au32,
            Run = 0x2u32,
            STATE_0x7a = 0x7au32,
            STATE_0x7c_sets_cam_mode_0x19 = 0x7cu32,
            STATE_0xbd = 0xbdu32,
            Self__Destruct_Complete = 0x38u32,
            Self__Destruct_Explode = 0x39u32,
            Self__Destruct_Start = 0x37u32,
            ShootNPC2BArtillery = 0xaeu32,
            Sit = 0x67u32,
            Slide = 0x3au32,
            Slomo_Cutscene = 0x19u32,
            Sprint = 0x3u32,
            StaggerWalk = 0xb3u32,
            Start9SLastState = 0xb9u32,
            State_0x1b = 0x1bu32,
            State_0x22 = 0x22u32,
            State_0x23 = 0x23u32,
            State_0x28 = 0x28u32,
            State_0x29 = 0x29u32,
            State_0x2f = 0x2fu32,
            State_0x31 = 0x31u32,
            State_0x32 = 0x32u32,
            State_0x34 = 0x34u32,
            State_0x3b = 0x3bu32,
            State_0x3c = 0x3cu32,
            State_0x3d = 0x3du32,
            State_0x3e = 0x3eu32,
            State_0x42 = 0x42u32,
            State_0x43 = 0x43u32,
            State_0x44 = 0x44u32,
            State_0x47 = 0x47u32,
            State_0x4a = 0x4au32,
            State_0x4b = 0x4bu32,
            State_0x4c = 0x4cu32,
            State_0x4d = 0x4du32,
            State_0x4e = 0x4eu32,
            State_0x4f = 0x4fu32,
            State_0x50 = 0x50u32,
            State_0x51 = 0x51u32,
            State_0x52 = 0x52u32,
            State_0x53 = 0x53u32,
            State_0x54 = 0x54u32,
            State_0x56 = 0x56u32,
            State_0x58 = 0x58u32,
            State_0x5a = 0x5au32,
            State_0x5b = 0x5bu32,
            State_0x5c = 0x5cu32,
            State_0x5d = 0x5du32,
            State_0x6a = 0x6au32,
            State_0x6c = 0x6cu32,
            State_0x70 = 0x70u32,
            State_0x89 = 0x89u32,
            State_0x99 = 0x99u32,
            State_0x9c = 0x9cu32,
            State_0xa = 0xau32,
            State_0xa1 = 0xa1u32,
            State_0xa2 = 0xa2u32,
            State_0xa3 = 0xa3u32,
            State_0xa4 = 0xa4u32,
            State_0xa5 = 0xa5u32,
            State_0xa8 = 0xa8u32,
            State_0xab = 0xabu32,
            State_0xad = 0xadu32,
            State_0xb0 = 0xb0u32,
            State_0xb1 = 0xb1u32,
            State_0xb2 = 0xb2u32,
            State_0xb4 = 0xb4u32,
            State_0xb5 = 0xb5u32,
            State_0xb6 = 0xb6u32,
            State_0xb8 = 0xb8u32,
            State_0xba = 0xbau32,
            State_0xc2 = 0xc2u32,
            State_0xc3 = 0xc3u32,
            State_0xca = 0xcau32,
            State_0xcb = 0xcbu32,
            State_0xcc = 0xccu32,
            State_0xcd = 0xcdu32,
            State_0xce = 0xceu32,
            State_0xd0 = 0xd0u32,
            State_0xd1 = 0xd1u32,
            State_0xd2 = 0xd2u32,
            State_6e = 0x6eu32,
            State_Podprogram_Cast_0xa6 = 0xa6u32,
            State_Wire_0xa9 = 0xa9u32,
            State_c4 = 0xc4u32,
            State_c6 = 0xc6u32,
            State_c7 = 0xc7u32,
            SupriseA = 0x57u32,
            Taunt_A2_2 = 0x17u32,
            Throw_Weapon_ = 0x18u32,
            TowerShootingState = 0x84u32,
            Training = 0x59u32,
            TurnToTargetState = 0x40u32,
            Turn_90_Deg_Right = 0x3fu32,
            UNKN_AF = 0xafu32,
            Use_Corpse = 0x1cu32,
            Use_Corpse_2_ = 0x1du32,
            Use_Corpse_3 = 0x1eu32,
            Vault = 0xeu32,
            VirusDamageStumbleMaybe = 0xcfu32,
            Walk = 0x1u32,
            Walk_Forward_Scripted = 0x55u32,
        });
        crate :: c_enum ! (Difficulty : u32 {
            Easy = 0x0u32,
            Hard = 0x2u32,
            Normal = 0x1u32,
            VeryHard = 0x3u32,
        });
        crate :: c_enum ! (HEADERS_BINARY : u32 {
            DNE = 0x444e45u32,
            ENIL = 0x454e494cu32,
            ETIR = 0x45544952u32,
            GBD = 0x474244u32,
            PERI = 0x50455249u32,
            RAVL = 0x5241564cu32,
            RITE = 0x52495445u32,
        });
        crate :: c_enum ! (LimitAction : u32 {
            Attack = 0x1u32,
            Dash = 0x2u32,
            Gun = 0x10u32,
            Jump = 0x8u32,
            None = 0x0u32,
            Self_Destruct = 0x40u32,
            Skill = 0x20u32,
            Sprint = 0x4u32,
            Walk = 0x80u32,
        });
        #[allow(non_upper_case_globals)]
        impl LimitAction {
            #[deprecated(note = "renamed to Gun")]
            pub const DashJump: Self = Self::Gun;
        }
        crate :: c_enum ! (PlayerNameSetState : u32 {
            EnteringName = 0x1u32,
            on_opening_the_name_entry_screen = 0x0u32,
            on_returning_to_main_menu_without_starting_the_new_game = 0x2u32,
        });
        crate :: c_enum ! (ResourceLoaderStatus : u32 {
            CHECKING = 0x1u32,
            LOADED = 0x2u32,
            NONE = 0x0u32,
            PENDING = 0x3u32,
        });
        crate :: c_enum ! (SkySphereStreamState : u32 {
            SKY_STREAM_IDLE = 0x1u32,
            SKY_STREAM_INIT = 0x0u32,
            SKY_STREAM_LOADING = 0x2u32,
            SKY_STREAM_RELEASE = 0x3u32,
        });
        crate :: c_enum ! (WindowMode : u32 {
            Borderless = 0x2u32,
            Fullscreen = 0x0u32,
            Windowed = 0x1u32,
        });
        crate :: c_enum ! (eObjIdLegacy : u32 {
            _2B = 0x10000u32,
            _2B_WarOutfit = 0x1000du32,
            _9S = 0x10200u32,
            _9S_Hacked_Enemy_Maybe = 0x10203u32,
            _9S_ReplicantOutfit = 0x1020du32,
            A2 = 0x10100u32,
            Ba0410EnemyCorpse = 0xf0410u32,
            Ba0410TPosingBigEnemy = 0xf0411u32,
            Ba20148HackingChest = 0xf2016u32,
            Ba2014BigChest = 0xf2015u32,
            Baloons = 0x42010u32,
            BehaviorAutoDoor = 0x70030u32,
            BehaviorBa = 0xf0000u32,
            BehaviorBg = 0xc0000u32,
            BehaviorBh = 0xe0000u32,
            BehaviorBullet = 0x40001u32,
            BehaviorDropDummy = 0x40106u32,
            BehaviorDropGlowingBall = 0x70010u32,
            BehaviorDropItem = 0x70001u32,
            BehaviorElevDoor = 0xf0203u32,
            BehaviorFlightUnit = 0x10010u32,
            BehaviorMovableBlock = 0xc20a0u32,
            BehaviorSetItem = 0x70000u32,
            BehaviorSetItemCorpse = 0x70020u32,
            BehaviorSetItemFeed = 0x70002u32,
            BehaviorStgBgItem = 0x70011u32,
            BehaviorTransporterBa = 0xf1100u32,
            BehaviorWeapon = 0x30000u32,
            Bgb006 = 0xcb006u32,
            BokuShi = 0x28000u32,
            EF0000 = 0x50000u32,
            ElevatorClosed = 0xf0105u32,
            Em0000 = 0x20000u32,
            Em0030Flyer = 0x20030u32,
            Em0030Speedster = 0x2b033u32,
            Em0050Jester = 0x20053u32,
            Emil = 0x11010u32,
            EndRollEnemy = 0x40009u32,
            EnemySpine = 0x31800u32,
            EsBase = 0x60000u32,
            HackingBlockSolid = 0x40015u32,
            HackingBomb = 0x4001cu32,
            HackingBoss = 0x40017u32,
            HackingDisappearingBox = 0x40019u32,
            HackingEnemy1 = 0x40011u32,
            HackingEnemy2 = 0x40013u32,
            HackingEnemy3 = 0x40014u32,
            HackingEnemy4 = 0x40016u32,
            HackingEnemy5 = 0x4001au32,
            HackingEnemy6 = 0x4001bu32,
            HackingEnemy7 = 0x40026u32,
            HackingEnemy8 = 0x4002au32,
            HackingHealOrb = 0x40018u32,
            INVALID = 0xffffffffu32,
            ItemChip = 0x40107u32,
            MachineCore = 0x40102u32,
            Money1 = 0x40100u32,
            Money2 = 0x40101u32,
            MoneyBig = 0x40103u32,
            MoneyGiant = 0x40104u32,
            MoneyGiant2 = 0x40105u32,
            NPCEngels = 0x11100u32,
            NPCRescamp1 = 0x12030u32,
            NPCRescamp2 = 0x12040u32,
            PodA = 0x33000u32,
            PodB = 0x33001u32,
            PodHammerModel = 0x34030u32,
            SkillExecutionSpear = 0x34000u32,
            Small_Chest = 0xf2014u32,
            Torch1 = 0x31071u32,
            Tower_Ending_E = 0xf0620u32,
            Weapon2 = 0x30050u32,
            Weapon6 = 0x30450u32,
            Weapon7 = 0x30610u32,
            WeaponEnemyGun = 0x31000u32,
            WeaponFaith = 0x30003u32,
            WeaponVC = 0x30070u32,
            Wepaon4 = 0x30071u32,
            Wepaon5 = 0x30240u32,
        });
    }
    pub mod QuestManager {
        crate :: c_enum ! (MailSendTarget : u32 {
            Send2B = 0x80000000u32,
            Send9S = 0x40000000u32,
            SendA2 = 0x20000000u32,
        });
        crate :: c_enum ! (MailSlotFlags : u32 {
            HIDDEN = 0x20000000u32,
            READ = 0x40000000u32,
            READ_BIT31 = 0x80000000u32,
        });
        #[allow(non_upper_case_globals)]
        impl MailSlotFlags {
            #[deprecated(note = "renamed to HIDDEN")]
            pub const NEW_UNREAD: Self = Self::HIDDEN;
            #[deprecated(note = "renamed to READ")]
            pub const RECEIVED: Self = Self::READ;
        }
        crate :: c_enum ! (QuestCategory : u32 {
            ACTIVE = 0x1u32,
            ALL = 0x3u32,
            ALL_EXCEPT_REQ = 0x9u32,
            AVAILABLE = 0x0u32,
            COMPLETED_MENU = 0x7u32,
            DONE = 0x4u32,
            FAILED = 0x2u32,
            FINISHED = 0x6u32,
            PAUSED = 0x8u32,
        });
        crate :: c_enum ! (QuestID : u32 {
            _11Bs_Memories = 0x19au32,
            Amnesia = 0x82u32,
            Anemones_Past = 0x7bu32,
            Animal_Care = 0x47u32,
            Camp_Development = 0x7au32,
            Culinary_Researcher = 0x214u32,
            Data_Analysis_Freak = 0xb4u32,
            Data_Analysis_Freak_2 = 0xb5u32,
            Data_on_the_Old_World = 0x208u32,
            Devolas_Request = 0x230u32,
            Emils_Determination = 0x384u32,
            Emils_Memories = 0x14au32,
            Family_Squabble = 0x28u32,
            Find_a_Present = 0xabu32,
            Gamblers_Colosseum__minus__DLC = 0x5bu32,
            Game_Dev_Machine_Lv1 = 0x122u32,
            Game_Dev_Machine_Lv2 = 0x123u32,
            Game_Dev_Machine_Lv3 = 0x124u32,
            Gathering_Keepsakes = 0x2d0u32,
            Half_minus_wit_Inventor = 0xf0u32,
            Heritage_of_the_Past = 0x24eu32,
            INVALID = 0xffffffffu32,
            Idiot_Savant = 0xfau32,
            Improving_Communications = 0xa0u32,
            Improving_Communications_162 = 0xa2u32,
            Jackass_Research = 0x96u32,
            Jean_minus_Pauls_Melancholy = 0x14u32,
            Lord_of_the_Valley = 0xd2u32,
            Lost_Girl = 0x6eu32,
            Mschine_Examination_1 = 0x1fu32,
            Mschine_Examination_2 = 0x20u32,
            Mysterious_Invitation__minus__DLC = 0x5fu32,
            Mysterious_Letter__minus__DLC = 0x55u32,
            Of_Machines_and_Beasts = 0x46u32,
            Parade_Escort = 0x2a8u32,
            Photographs = 0x154u32,
            Play_with_Us = 0xddu32,
            Popolas_Errand = 0x231u32,
            Reconnaissance_Squad = 0x226u32,
            Resistance_Disappeareance = 0x8cu32,
            Retrieve_the_Confidential_Intel = 0x280u32,
            Robo_Dojo__minus__Black_Belt = 0x66u32,
            Robo_Dojo__minus__Brown_Belt = 0x65u32,
            Robo_Dojo__minus__Red_Belt = 0x68u32,
            Robo_Dojo__minus__Red_and_White_Belt = 0x67u32,
            Robo_Dojo__minus__White_Belt = 0x64u32,
            Sorting_Trouble = 0x28au32,
            Sorting_Trouble_2 = 0x28bu32,
            Sorting_Trouble_3 = 0x28cu32,
            Speed_Star = 0x12cu32,
            Stamp_Collection = 0x294u32,
            Storage_Element = 0xdeu32,
            Terminal_Repairs = 0xaau32,
            The_Managers_Request = 0x79u32,
            The_Permanent_Recluse = 0x322u32,
            The_Recluse = 0x320u32,
            The_Recluse_Stays_Home = 0x321u32,
            The_Supply_Traders_Request = 0x78u32,
            The_Twins_Request = 0x232u32,
            The_Wandering_Couple = 0x1f4u32,
            The_Weapon_Dealers_Request = 0x302u32,
            Treasure_Hunt_at_the_Castle = 0x1b8u32,
            Trial_of_Sand = 0x5cu32,
            Turf_War = 0x48u32,
            Underground_Colosseum__minus__DLC = 0x5au32,
            Unused_Quest_Entry_Androids = 0x83u32,
            Unused_Quest_Entry_Machines = 0x1d6u32,
            Vanquish_the_Bad_Bot = 0xdcu32,
            YoRHa_Betrayers = 0x21cu32,
        });
        crate :: c_enum ! (QuestLoadState : u32 {
            CLEANUP = 0x4u32,
            ERROR = 0x5u32,
            LOADING = 0x1u32,
            POST_PROCESSING = 0x2u32,
            READY = 0x3u32,
            UNLOADED = 0x0u32,
        });
        crate :: c_enum ! (QuestPromptTextType : u32 {
            ACCEPTED = 0x0u32,
            COMPLETE = 0x1u32,
            NONE = 0xffffffffu32,
            REPAIR_COMPLETE = 0x3u32,
            REPORTED_REQUEST = 0x2u32,
        });
        crate :: c_enum ! (QuestStateValue : u32 {
            QUEST_STATE_CLEAR = 0x0u32,
            QUEST_STATE_DONE = 0x1u32,
            QUEST_STATE_END = 0x3u32,
            QUEST_STATE_FAIL_1 = 0xc9u32,
            QUEST_STATE_FAIL_BASE = 0xc8u32,
            QUEST_STATE_FIN = 0x2u32,
            QUEST_STATE_FIN_ALT = 0x4u32,
            QUEST_STATE_RUN_1 = 0x65u32,
            QUEST_STATE_RUN_2 = 0x66u32,
            QUEST_STATE_RUN_BASE = 0x64u32,
            STATE_INVALID = 0xffffffffu32,
            TRANSLATED_STATE_BREAK = 0x8u32,
            TRANSLATED_STATE_FIN = 0x6u32,
        });
        crate :: c_enum ! (StateBinds : u32 {
            BIND_ITEM = 0x6u32,
            BIND_LEVEL = 0x7u32,
            BIND_QUEST_OFF = 0x5u32,
            BIND_QUEST_ON = 0x4u32,
            BIND_STATE_OFF = 0x3u32,
            BIND_STATE_ON = 0x2u32,
        });
        crate :: c_enum ! (TranslatedQuestState : u32 {
            TRANSLATED_STATE_BREAK = 0x8u32,
            TRANSLATED_STATE_DONE = 0x4u32,
            TRANSLATED_STATE_FIN = 0x6u32,
            TRANSLATED_STATE_INVALID = 0x0u32,
        });
        crate :: c_enum ! (ConditionType : u16 {
            Grid = 0x4u16,
            IgnoreDone = 0x9u16,
            IgnoreReq = 0xbu16,
            OrGroup = 0x8u16,
            Phase = 0x1u16,
            PhaseSubphase = 0x2u16,
            Quest = 0x7u16,
            ReqMarker = 0xau16,
            Room = 0x3u16,
            ScenarioFlag = 0x6u16,
            SceneState = 0x5u16,
        });
    }
    crate :: c_enum ! (SaveLoadOverride : u32 {
        SAVELOAD_OVERRIDE_ICON_ONLY = 0x1u32,
        SAVELOAD_OVERRIDE_NONE = 0x0u32,
        SAVELOAD_OVERRIDE_SILENT_BUSY = 0x2u32,
    });
    crate :: c_enum ! (QuestId : u32 {
        qb80_dat = 0xb80000u32,
    });
}
pub mod cModel {
    pub mod Behavior {
        pub mod BAB {
            pub mod Player {
                crate :: c_enum ! (BehaviorMode : u32 {
                    BuddyBasicAI = 0x1u32,
                    LocalPlayer = 0x0u32,
                });
                crate :: c_enum ! (BehaviorStateFlags : u32 {
                    HAS_BONE_HIERARCHY = 0x20u32,
                    HAS_ZONE_FADE = 0x400u32,
                    IS_ACTIVE = 0x1u32,
                    IS_CULL_CHUNK_HIDDEN = 0x80u32,
                    IS_HIDDEN = 0x8u32,
                    IS_SUSPEND = 0x4u32,
                    SKIPS_CLOTH_SIM_MAYBE = 0x100000u32,
                    SKIP_ATTACHMENT_ROTATION = 0x40u32,
                    VISIBILITY_MANAGED = 0x100u32,
                    VISIBILITY_SEAMLESS_MAP = 0x200u32,
                });
                crate :: c_enum ! (Flag1PauseRel : u32 {
                    BIT_16 = 0x8000u32,
                    BIT_30 = 0x20000000u32,
                    BIT_31 = 0x40000000u32,
                    BIT_4 = 0x8u32,
                    BIT_5 = 0x10u32,
                    UNKN_1 = 0x400000u32,
                });
                crate :: c_enum ! (Flag2PauseRelated : u32 {
                    BIT_14 = 0x2000u32,
                    BIT_22 = 0x200000u32,
                    BIT_28 = 0x8000000u32,
                    BIT_32_GAME_PAUSED = 0x80000000u32,
                });
                crate :: c_enum ! (ItemIdType : u32 {
                    ItemCategory0 = 0x0u32,
                    ItemCategory1 = 0x1u32,
                    ItemCategory2 = 0x2u32,
                    ItemCategory3 = 0x3u32,
                    ItemCategory4 = 0x4u32,
                    ItemCategory5 = 0x5u32,
                    ItemCategory6 = 0x6u32,
                    ItemCategory7 = 0x7u32,
                    invalid = 0xffffffffu32,
                });
                crate :: c_enum ! (ItemStatus : u32 {
                    active = 0x70000u32,
                    inactive = 0xffffffffu32,
                });
                crate :: c_enum ! (PlayerModeFlags : u32 {
                    GhostState = 0x20u32,
                    HackingUnit = 0x4000u32,
                    UNKN_1 = 0x100000u32,
                });
                crate :: c_enum ! (RunSpeedType : u32 {
                    InDialog = 0x1u32,
                    NormalMaybe = 0x0u32,
                });
                crate :: c_enum ! (SceneWindMode : u32 {
                    FROM_SCENE = 0x1u32,
                    TO_SCENE = 0x2u32,
                    USE_SCENE_DIR = 0x3u32,
                });
                crate :: c_enum ! (ShootingCamState : u32 {
                    CamBehind = 0x4u32,
                    CamBehindBack = 0xau32,
                    CamBehindBoost = 0x5u32,
                    CamChange = 0x6u32,
                    CamQuater = 0x1u32,
                    CamQuaterBack = 0x8u32,
                    CamSide = 0x3u32,
                    CamTop = 0x2u32,
                    CamTopBack = 0x9u32,
                    CamTopFall = 0x7u32,
                });
            }
            pub mod BaAnimal {
                crate :: c_enum ! (Baa000State : u32 {
                    BAA000_STATE_ALERT = 0x5u32,
                    BAA000_STATE_CORPSE = 0xeu32,
                    BAA000_STATE_DEAD = 0x13u32,
                    BAA000_STATE_DOWNED = 0x14u32,
                    BAA000_STATE_FALL_OR_JUMP = 0x3u32,
                    BAA000_STATE_FEED = 0xcu32,
                    BAA000_STATE_FLEE = 0xau32,
                    BAA000_STATE_IDLE_MOTION = 0x9u32,
                    BAA000_STATE_INIT_CORPSE = 0x15u32,
                    BAA000_STATE_NEUTRAL = 0x0u32,
                    BAA000_STATE_NO_ANIMAL_AREA = 0x7u32,
                    BAA000_STATE_REST = 0x16u32,
                    BAA000_STATE_RIDDEN_BRAKE = 0x1du32,
                    BAA000_STATE_RIDDEN_FALL = 0x1fu32,
                    BAA000_STATE_RIDDEN_GALLOP = 0x1bu32,
                    BAA000_STATE_RIDDEN_IDLE = 0x18u32,
                    BAA000_STATE_RIDDEN_JUMP = 0x1eu32,
                    BAA000_STATE_RIDDEN_LAND_A = 0x20u32,
                    BAA000_STATE_RIDDEN_LAND_B = 0x21u32,
                    BAA000_STATE_RIDDEN_RUN = 0x1au32,
                    BAA000_STATE_RIDDEN_TURN = 0x1cu32,
                    BAA000_STATE_RIDDEN_WALK = 0x19u32,
                    BAA000_STATE_RIDE_END = 0x17u32,
                    BAA000_STATE_RUN = 0x2u32,
                    BAA000_STATE_WALK = 0x1u32,
                });
                crate :: c_enum ! (Baa010State : u32 {
                    BAA010_STATE_ALERT = 0xau32,
                    BAA010_STATE_CORPSE = 0x10u32,
                    BAA010_STATE_DEAD = 0x12u32,
                    BAA010_STATE_DOWNED = 0x13u32,
                    BAA010_STATE_FALL_OR_JUMP = 0x4u32,
                    BAA010_STATE_FLEE = 0xcu32,
                    BAA010_STATE_IDLE_MOTION = 0xbu32,
                    BAA010_STATE_NEUTRAL = 0x0u32,
                    BAA010_STATE_NO_ANIMAL_AREA = 0x9u32,
                    BAA010_STATE_REST = 0x16u32,
                    BAA010_STATE_RIDDEN_BRAKE = 0x1cu32,
                    BAA010_STATE_RIDDEN_FALL = 0x1eu32,
                    BAA010_STATE_RIDDEN_GALLOP = 0x1bu32,
                    BAA010_STATE_RIDDEN_IDLE = 0x18u32,
                    BAA010_STATE_RIDDEN_JUMP = 0x1du32,
                    BAA010_STATE_RIDDEN_LAND_A = 0x1fu32,
                    BAA010_STATE_RIDDEN_LAND_B = 0x20u32,
                    BAA010_STATE_RIDDEN_RUN = 0x1au32,
                    BAA010_STATE_RIDDEN_WALK = 0x19u32,
                    BAA010_STATE_RIDE_END = 0x17u32,
                    BAA010_STATE_RIDE_MOUNT = 0x15u32,
                    BAA010_STATE_TURN_RECOVER = 0xeu32,
                    BAA010_STATE_WATCH_PLAYER = 0xfu32,
                });
                crate :: c_enum ! (Baa020State : u32 {
                    BAA020_STATE_ALERT = 0x1u32,
                    BAA020_STATE_DESPAWN = 0x8u32,
                    BAA020_STATE_FLY = 0x4u32,
                    BAA020_STATE_HIDE = 0x7u32,
                    BAA020_STATE_HOVER = 0x6u32,
                    BAA020_STATE_NEUTRAL = 0x0u32,
                    BAA020_STATE_RUN = 0x3u32,
                    BAA020_STATE_TAKEOFF = 0x5u32,
                    BAA020_STATE_WANDER = 0x2u32,
                });
            }
            pub mod BehaviorBullet {
                crate :: c_enum ! (BulletType : u32 {
                    ANCHOR_DUMMY = 0x28u32,
                    ATTACHED_EFFECT = 0x13u32,
                    BEZIER_CURVE_PATH = 0x19u32,
                    DEBRIS_FLIGHT_AUDIO = 0x2au32,
                    EM1100_TARGET_ORB = 0x29u32,
                    EXPANDING_BURST_SHOT = 0x24u32,
                    EXPLODING_RING_LASER = 0xeu32,
                    GRAVITY_ARC_SHOT = 0x3u32,
                    GRAVITY_VORTEX = 0x2u32,
                    GROUND_BLADE_WAVE = 0xfu32,
                    HACKING_BEAM = 0x27u32,
                    HACKING_EXPLOSION = 0x12u32,
                    HACKING_HOMING_SHOT = 0x2bu32,
                    HACKING_LASER = 0x26u32,
                    HACKING_SHOT = 0x25u32,
                    HACKING_TETHER = 0x17u32,
                    HAP_SHOOTING_LASER = 0x1cu32,
                    LASER_BEAM = 0x15u32,
                    LINEAR_DRIFT_SHOT = 0x9u32,
                    LOBBED_BOMB = 0xbu32,
                    LOCKON_STRIKE_SHOT = 0xcu32,
                    NONE = 0x0u32,
                    OMEN_BOMB = 0x10u32,
                    PLAYER_ATTACK_WAVE = 0x1bu32,
                    POD_BEAM_TETHER = 0x18u32,
                    POD_CLUSTER_BOMB_CHILD = 0x5u32,
                    POD_CLUSTER_BOMB_PARENT = 0x4u32,
                    POD_MISSILE_BOMB = 0x6u32,
                    POD_PROGRAM_EM_BOMB = 0x1fu32,
                    POD_PROGRAM_FLASH_BOMB = 0x20u32,
                    POD_PROGRAM_GRAVITY = 0x22u32,
                    POD_PROGRAM_SLOW = 0x1du32,
                    POD_PROGRAM_SMOKE_BOMB = 0x21u32,
                    POD_PROGRAM_TARGET_BOMB = 0x1eu32,
                    POD_PROGRAM_WIRE = 0x23u32,
                    POD_PROXIMITY_MINE = 0x7u32,
                    POD_SPEAR_GROUND_TETHER = 0x2cu32,
                    PULSE_SHOCKWAVE = 0x8u32,
                    RING_LASER = 0xdu32,
                    SONIC_BOOM_SHOCKWAVE = 0x11u32,
                    STANDARD_SHOT = 0x1u32,
                    TARGETED_MORTAR_SHOT = 0xau32,
                    TAUNT_WAVE_PROJECTILE = 0x1au32,
                    TIMED_BEAM_EFFECT = 0x14u32,
                    WEAPON_BEAM_TETHER = 0x16u32,
                });
                #[allow(non_upper_case_globals)]
                impl BulletType {
                    #[deprecated(note = "renamed to ANCHOR_DUMMY")]
                    pub const TYPE_0x28: Self = Self::ANCHOR_DUMMY;
                    #[deprecated(note = "renamed to ATTACHED_EFFECT")]
                    pub const TYPE_0x13: Self = Self::ATTACHED_EFFECT;
                    #[deprecated(note = "renamed to BEZIER_CURVE_PATH")]
                    pub const TYPE_0x19: Self = Self::BEZIER_CURVE_PATH;
                    #[deprecated(note = "renamed to DEBRIS_FLIGHT_AUDIO")]
                    pub const TYPE_0x2a: Self = Self::DEBRIS_FLIGHT_AUDIO;
                    #[deprecated(note = "renamed to EM1100_TARGET_ORB")]
                    pub const TYPE_0x29: Self = Self::EM1100_TARGET_ORB;
                    #[deprecated(note = "renamed to EXPANDING_BURST_SHOT")]
                    pub const TYPE_0x24: Self = Self::EXPANDING_BURST_SHOT;
                    #[deprecated(note = "renamed to EXPLODING_RING_LASER")]
                    pub const TYPE_0xe: Self = Self::EXPLODING_RING_LASER;
                    #[deprecated(note = "renamed to GRAVITY_ARC_SHOT")]
                    pub const TYPE_3: Self = Self::GRAVITY_ARC_SHOT;
                    #[deprecated(note = "renamed to GRAVITY_VORTEX")]
                    pub const TYPE_2: Self = Self::GRAVITY_VORTEX;
                    #[deprecated(note = "renamed to GROUND_BLADE_WAVE")]
                    pub const TYPE_0xf: Self = Self::GROUND_BLADE_WAVE;
                    #[deprecated(note = "renamed to HACKING_BEAM")]
                    pub const TYPE_0x27: Self = Self::HACKING_BEAM;
                    #[deprecated(note = "renamed to HACKING_EXPLOSION")]
                    pub const TYPE_0x12: Self = Self::HACKING_EXPLOSION;
                    #[deprecated(note = "renamed to HACKING_HOMING_SHOT")]
                    pub const TYPE_0x2b: Self = Self::HACKING_HOMING_SHOT;
                    #[deprecated(note = "renamed to HACKING_LASER")]
                    pub const TYPE_0x26: Self = Self::HACKING_LASER;
                    #[deprecated(note = "renamed to HACKING_SHOT")]
                    pub const TYPE_0x25: Self = Self::HACKING_SHOT;
                    #[deprecated(note = "renamed to HACKING_TETHER")]
                    pub const TYPE_0x17: Self = Self::HACKING_TETHER;
                    #[deprecated(note = "renamed to HAP_SHOOTING_LASER")]
                    pub const TYPE_0x1c: Self = Self::HAP_SHOOTING_LASER;
                    #[deprecated(note = "renamed to LASER_BEAM")]
                    pub const TYPE_0x15: Self = Self::LASER_BEAM;
                    #[deprecated(note = "renamed to LINEAR_DRIFT_SHOT")]
                    pub const TYPE_9: Self = Self::LINEAR_DRIFT_SHOT;
                    #[deprecated(note = "renamed to LOBBED_BOMB")]
                    pub const TYPE_0xb: Self = Self::LOBBED_BOMB;
                    #[deprecated(note = "renamed to LOCKON_STRIKE_SHOT")]
                    pub const TYPE_0xc: Self = Self::LOCKON_STRIKE_SHOT;
                    #[deprecated(note = "renamed to NONE")]
                    pub const TYPE_0_ESP_WEAPON_DUMMY_MAYBE: Self = Self::NONE;
                    #[deprecated(note = "renamed to OMEN_BOMB")]
                    pub const TYPE_0x10: Self = Self::OMEN_BOMB;
                    #[deprecated(note = "renamed to PLAYER_ATTACK_WAVE")]
                    pub const TYPE_0x1b: Self = Self::PLAYER_ATTACK_WAVE;
                    #[deprecated(note = "renamed to POD_BEAM_TETHER")]
                    pub const TYPE_0x18: Self = Self::POD_BEAM_TETHER;
                    #[deprecated(note = "renamed to POD_CLUSTER_BOMB_CHILD")]
                    pub const TYPE_5: Self = Self::POD_CLUSTER_BOMB_CHILD;
                    #[deprecated(note = "renamed to POD_CLUSTER_BOMB_PARENT")]
                    pub const TYPE_4: Self = Self::POD_CLUSTER_BOMB_PARENT;
                    #[deprecated(note = "renamed to POD_MISSILE_BOMB")]
                    pub const TYPE_6: Self = Self::POD_MISSILE_BOMB;
                    #[deprecated(note = "renamed to POD_PROGRAM_EM_BOMB")]
                    pub const TYPE_0x1f: Self = Self::POD_PROGRAM_EM_BOMB;
                    #[deprecated(note = "renamed to POD_PROGRAM_FLASH_BOMB")]
                    pub const TYPE_0x20: Self = Self::POD_PROGRAM_FLASH_BOMB;
                    #[deprecated(note = "renamed to POD_PROGRAM_GRAVITY")]
                    pub const TYPE_0x22: Self = Self::POD_PROGRAM_GRAVITY;
                    #[deprecated(note = "renamed to POD_PROGRAM_SLOW")]
                    pub const TYPE_0x1d: Self = Self::POD_PROGRAM_SLOW;
                    #[deprecated(note = "renamed to POD_PROGRAM_SMOKE_BOMB")]
                    pub const TYPE_0x21: Self = Self::POD_PROGRAM_SMOKE_BOMB;
                    #[deprecated(note = "renamed to POD_PROGRAM_TARGET_BOMB")]
                    pub const TYPE_0x1e: Self = Self::POD_PROGRAM_TARGET_BOMB;
                    #[deprecated(note = "renamed to POD_PROGRAM_WIRE")]
                    pub const TYPE_0x23: Self = Self::POD_PROGRAM_WIRE;
                    #[deprecated(note = "renamed to POD_PROXIMITY_MINE")]
                    pub const TYPE_7: Self = Self::POD_PROXIMITY_MINE;
                    #[deprecated(note = "renamed to POD_SPEAR_GROUND_TETHER")]
                    pub const TYPE_0x2c: Self = Self::POD_SPEAR_GROUND_TETHER;
                    #[deprecated(note = "renamed to PULSE_SHOCKWAVE")]
                    pub const TYPE_8: Self = Self::PULSE_SHOCKWAVE;
                    #[deprecated(note = "renamed to RING_LASER")]
                    pub const TYPE_0xd: Self = Self::RING_LASER;
                    #[deprecated(note = "renamed to SONIC_BOOM_SHOCKWAVE")]
                    pub const TYPE_0x11: Self = Self::SONIC_BOOM_SHOCKWAVE;
                    #[deprecated(note = "renamed to STANDARD_SHOT")]
                    pub const TYPE_1: Self = Self::STANDARD_SHOT;
                    #[deprecated(note = "renamed to TARGETED_MORTAR_SHOT")]
                    pub const TYPE_0xa: Self = Self::TARGETED_MORTAR_SHOT;
                    #[deprecated(note = "renamed to TAUNT_WAVE_PROJECTILE")]
                    pub const TYPE_0x1a: Self = Self::TAUNT_WAVE_PROJECTILE;
                    #[deprecated(note = "renamed to TIMED_BEAM_EFFECT")]
                    pub const TYPE_0x14: Self = Self::TIMED_BEAM_EFFECT;
                    #[deprecated(note = "renamed to WEAPON_BEAM_TETHER")]
                    pub const TYPE_0x16_WEAPON_ET0001: Self = Self::WEAPON_BEAM_TETHER;
                }
                #[allow(non_camel_case_types)]
                #[deprecated(note = "renamed to BulletType")]
                pub type BulletTypeMaybe = BulletType;
            }
            pub mod Pl0000 {
                crate :: c_enum ! (LockonState : u32 {
                    LockedOn = 0x4u32,
                    NormalMaybe = 0x1u32,
                    UNKN_1 = 0x0u32,
                    UNKN_3 = 0x2u32,
                    UNKN_4 = 0x3u32,
                });
            }
            crate :: c_enum ! (EItemUICategory : u32 {
                UI_CAT_ACHIEVEMENT = 0x2u32,
                UI_CAT_CONSUMABLE = 0x0u32,
                UI_CAT_FISH = 0x7u32,
                UI_CAT_INVALID = 0xffffffffu32,
                UI_CAT_PLUGIN_CHIP = 0x5u32,
                UI_CAT_POD = 0x3u32,
                UI_CAT_POD_PROGRAM = 0x4u32,
                UI_CAT_STORAGE_UPGRADE = 0x6u32,
                UI_CAT_WEAPON = 0x1u32,
            });
            crate :: c_enum ! (Flags888 : u32 {
                FLAG_0x40000 = 0x40000u32,
                FLAG_0x80000 = 0x80000u32,
            });
            crate :: c_enum ! (FlightUnitEventRno : u32 {
                FLIGHT_UNIT_RNO_SET_BODY_BLACK = 0x1u32,
                FLIGHT_UNIT_RNO_SET_BODY_WHITE = 0x0u32,
            });
            crate :: c_enum ! (WAIT_FLAGS : u32 {
                WaitRequested = 0x1u32,
            });
        }
        pub mod StateMachine {
            crate :: c_enum ! (ENpcState : u32 {
                AttackStateNPC = 0x8u32,
                AwayPathStateNPC = 0x10u32,
                AwayStateNPC = 0xfu32,
                BezierJumpStateNPC = 0x25u32,
                BodyStateNPC = 0x1u32,
                BunkerPathStateNPC = 0x12u32,
                CloseStateNPC = 0x7u32,
                DamageStateNPC = 0x9u32,
                ElevatorStateNPC = 0x11u32,
                EscapeStateNPC = 0xau32,
                FlightStateNPC = 0xcu32,
                FollowStateNPC = 0x4u32,
                IdleStateNPC = 0x2u32,
                MotionSetStateNPC = 0x13u32,
                MoveOnWaypointStateNPC = 0x5u32,
                Pl1000DieStateNPC = 0x1au32,
                Pl1000FollowStateNPC = 0x15u32,
                Pl1000HitAttentionStateNPC = 0x1du32,
                Pl1000HitScareStateNPC = 0x1cu32,
                Pl1000JetComeInStateNPC = 0x17u32,
                Pl1000JetComeOutStateNPC = 0x18u32,
                Pl1000PlayableStateNPC = 0x19u32,
                Pl1000ScareStateNPC = 0x1bu32,
                Pl1000StandStateNPC = 0x14u32,
                Pl1000WhiteFlagStateNPC = 0x16u32,
                Pl1001ComeOutStateNPC = 0x22u32,
                Pl1001FollowStateNPC = 0x1eu32,
                Pl1001OptionStateNPC = 0x1fu32,
                Pl1001PlayableStateNPC = 0x20u32,
                Pl1001ScareStateNPC = 0x21u32,
                Pl1020Close9sStateNPC = 0x24u32,
                Pl1020DownStateNPC = 0x23u32,
                RequestAnimStateNPC = 0x26u32,
                RequestMoveStateNPC = 0x27u32,
                RequestPathStateNPC = 0x29u32,
                RequestRouteStateNPC = 0x2au32,
                RequestTurnStateNPC = 0x28u32,
                ScareStateNPC = 0xeu32,
                StandStateNPC = 0xbu32,
                SupportStateNPC = 0x6u32,
                TalkStateNPC = 0x3u32,
                WarpStateNPC = 0xdu32,
            });
            crate :: c_enum ! (NpcBodyAnimationState : u32 {
                Dash = 0x7u32,
                DashStop = 0x8u32,
                EscapeEnd_Front = 0xbu32,
                EscapeLoop_Front = 0xau32,
                EscapeStart_Front = 0x9u32,
                EscapeToDash_Front = 0xcu32,
                Idle = 0x1u32,
                JumpEnd_Dash = 0x18u32,
                JumpEnd_Idle = 0x16u32,
                JumpEnd_Run = 0x17u32,
                JumpLoop_Dash = 0x15u32,
                JumpLoop_Idle = 0x13u32,
                JumpLoop_Run = 0x14u32,
                JumpStart_Dash = 0xfu32,
                JumpStart_Idle = 0xdu32,
                JumpStart_Run = 0xeu32,
                JumpUp_Dash = 0x12u32,
                JumpUp_Idle = 0x10u32,
                JumpUp_Run = 0x11u32,
                None = 0x0u32,
                RunLoop = 0x4u32,
                RunStart = 0x3u32,
                RunStop = 0x6u32,
                RunStop_Early = 0x5u32,
                Walk = 0x2u32,
            });
        }
        pub mod EmBase {
            crate :: c_enum ! (Em1100SatelliteState : u32 {
                EM1100_SAT_ACTIVE_MESH0 = 0x0u32,
                EM1100_SAT_BACKWALL_OFF = 0x2u32,
                EM1100_SAT_BACKWALL_ONLY_MESH1 = 0x6u32,
                EM1100_SAT_BACKWALL_ON_MESH1 = 0x1u32,
                EM1100_SAT_HIDDEN_INACTIVE = 0x5u32,
                EM1100_SAT_STAGE_3 = 0x3u32,
                EM1100_SAT_STAGE_4 = 0x4u32,
            });
            crate :: c_enum ! (NoticeAreaFlags : u32 {
                FIRE = 0x2u32,
                GRAVITY = 0x4u32,
                NONE = 0x0u32,
                SLOW = 0x1u32,
            });
        }
        pub mod Funnel {
            crate :: c_enum ! (EPodFiringMode : u32 {
                POD_MODE_BOMB = 0x4u32,
                POD_MODE_FACE = 0x0u32,
                POD_MODE_GATLING = 0x1u32,
                POD_MODE_LASER = 0x2u32,
                POD_MODE_RADAR = 0x6u32,
                POD_MODE_ROCKET = 0x3u32,
                POD_MODE_THUNDER = 0x5u32,
            });
            crate :: c_enum ! (FishingState : u32 {
                Bait_Flying_Towards_Water = 0x3u32,
                New_Name = 0x33u32,
                PodState_Success = 0x19u32,
                PodState_Unkn_2 = 0x3cu32,
                Pod_Dip_Under_Water = 0x15u32,
                Ready_To_Throw = 0x1u32,
                Water_Neutral = 0x7u32,
            });
        }
        pub mod Obj {
            crate :: c_enum ! (ObjFlags : u32 {
                Active = 0x4u32,
                BIT0 = 0x1u32,
                BIT1 = 0x2u32,
                BIT3 = 0x8u32,
                BIT30 = 0x40000000u32,
                BIT4 = 0x10u32,
                BIT5 = 0x20u32,
                BIT6 = 0x40u32,
                NPC = 0x80000u32,
                NoAttack = 0x200u32,
                Target = 0x40000u32,
            });
        }
        pub mod SoundArea {
            crate :: c_enum ! (eSoundAreaFieldType : u32 {
                FIELD_BGM = 0x1u32,
                FIELD_EFFECT = 0x2u32,
                FIELD_SE = 0x0u32,
            });
            crate :: c_enum ! (eSoundAreaShapeType : u32 {
                SHAPE_BORDER = 0x64u32,
                SHAPE_BOX = 0xau32,
                SHAPE_CYLINDER = 0xfu32,
                SHAPE_LINE = 0x1u32,
                SHAPE_PRISM = 0xbu32,
                SHAPE_RAIL = 0xc8u32,
                SHAPE_SPHERE = 0x0u32,
                SHAPE_WALL = 0x2u32,
            });
        }
        crate :: c_enum ! (BehaviorRnoEvent : u32 {
            RNO_DISABLE_CLOTH = 0x61u32,
            RNO_ENABLE_CLOTH = 0x60u32,
            RNO_PHASE_ENTER = 0x63u32,
            RNO_PHASE_LEAVE = 0x62u32,
            RNO_PL_RECORD_PHASE = 0x3u32,
            RNO_PL_RESET = 0x0u32,
            RNO_PL_SPAWN_FLIGHT_UNIT = 0x4u32,
            RNO_PL_UPDATE_WEAPONS = 0x1u32,
            RNO_PL_WRITE_POD = 0x2u32,
            RNO_RESET_MODEL = 0x5eu32,
            RNO_RESET_ROTATION = 0x5fu32,
        });
        crate :: c_enum ! (EItemIdType : u32 {
            INVALID = 0xffffffffu32,
            ITEM_TYPE_ACHIEVEMENT = 0x5u32,
            ITEM_TYPE_ARCHIVE = 0x4u32,
            ITEM_TYPE_CONSUMABLE = 0x0u32,
            ITEM_TYPE_GALLERY = 0x7u32,
            ITEM_TYPE_INVALID = 0x8u32,
            ITEM_TYPE_PLUGIN_CHIP = 0x3u32,
            ITEM_TYPE_POD_PROGRAM = 0x2u32,
            ITEM_TYPE_STORAGE_UPGRADE = 0x6u32,
            ITEM_TYPE_WEAPON = 0x1u32,
        });
        crate :: c_enum ! (EntityFlags : u32 {
            CLEAR = 0x2u32,
            WAIT_ASSETS_REFERENCED = 0x1u32,
        });
        crate :: c_enum ! (GlobalGraphicFlags1 : u32 {
            BIT_16 = 0x8000u32,
        });
        crate :: c_enum ! (LIFT_ARRIVAL_STATE : u32 {
            INACTIVE = 0xffffffffu32,
            NORMAL_NO_ANIM = 0x0u32,
            READY = 0x64u32,
            SPAWNING = 0x1u32,
        });
        crate :: c_enum ! (ModelnfoMode : u32 {
            MAYBE_DITHER_OR_PARTIAL_TRANS = 0x40u32,
            VISIBLE = 0x2u32,
        });
        crate :: c_enum ! (SOUND_LOOKUP_MODE : u32 {
            FAST_HASH_LOOKUP = 0x0u32,
            NO_VALIDATION = 0x1u32,
            SLOW_STRING_SEARCH = 0x2u32,
        });
        crate :: c_enum ! (SoundEventFlags : u32 {
            SOUND_EVENT_FLAG_NONE = 0x0u32,
            SOUND_FLAG_CALLBACK = 0x1u32,
            SOUND_FLAG_LISTENER_ATTACHED = 0x800000u32,
        });
        crate :: c_enum ! (SoundRequestFlags : u32 {
            BACKGROUND_MUSIC = 0x80u32,
            SIMPLE_2D_SOUND = 0x20u32,
            USE_EXPLICIT_POS = 0x40u32,
        });
        crate :: c_enum ! (WeaponFlags3b54 : u32 {
            FLAG_0x80000000 = 0x80000000u32,
            FLAG_1 = 0x1u32,
        });
    }
    pub mod BehaviorEx {
        crate :: c_enum ! (ExAtkComboFlags0 : u32 {
            AIRFLOAT = 0x10000u32,
            BACKJUMP = 0x1u32,
            CHG_TARGET = 0x2u32,
            END = 0x20000000u32,
            FALL = 0x1000u32,
            FLOATUP = 0x80u32,
            FREEFALL = 0x20u32,
            HIT_M = 0x200u32,
            JUMPKICK = 0x4000u32,
            JUMPUP = 0x40000u32,
            JUMPUPCNT = 0x20000u32,
            JUMPUPKICK = 0x2000u32,
            LANDING_END = 0x40u32,
            LAND_M = 0x800u32,
            LAND_SEQ_M = 0x400u32,
            LOOP = 0x200000u32,
            MOT_WAIT = 0x80000u32,
            NOKILL_EFF = 0x8u32,
            None = 0x0u32,
            OFF_M = 0x10000000u32,
            OFF_SEQ_M = 0x8000000u32,
            ON_M = 0x80000000u32,
            RAPID_ADD = 0x400000u32,
            RAPID_FAST = 0x4000000u32,
            RAPID_M = 0x2000000u32,
            RAPID_ONCE_M = 0x1000000u32,
            RAPID_TIME = 0x100000u32,
            SCRHIT_M = 0x100u32,
            SLOWFALL = 0x10u32,
            TIME = 0x40000000u32,
            TRIG_M = 0x800000u32,
        });
        crate :: c_enum ! (ExAtkComboFlags1 : u32 {
            ATKWAIT_KEEP = 0x2u32,
            BLEND_6 = 0x1000000u32,
            BLEND_9 = 0x2000000u32,
            BLEND_D = 0x4000000u32,
            BLEND_U = 0x8000000u32,
            CMD_ANIM = 0x800000u32,
            COMBO_STOP = 0x40000u32,
            DIR_ANIM_D = 0x200000u32,
            DIR_ANIM_L = 0x80000u32,
            DIR_ANIM_R = 0x100000u32,
            DIR_ANIM_U = 0x400000u32,
            EFF_CON = 0x20000000u32,
            EFF_LOOP = 0x4000u32,
            EFF_MOT = 0x20000u32,
            ESCAPE = 0x8u32,
            ESC_CON = 0x10000000u32,
            ESC_HL_CLEAR = 0x1u32,
            ESC_WITCH = 0x4u32,
            HIT_EFF = 0x200u32,
            JOYDIR = 0x2000u32,
            JOYDIR_SLOW = 0x100u32,
            LOCKKEEP = 0x8000u32,
            MOVE = 0x1000u32,
            MOVE_CERTAINLY = 0x20u32,
            NEAR2_M = 0x400u32,
            NEAR_M = 0x800u32,
            NOHIT_CLEAR = 0x10000u32,
            NO_ATK_CLEAR = 0x40u32,
            NO_DAMAGE = 0x80u32,
            None = 0x0u32,
            OFF_DASH = 0x10u32,
            OFF_FALL = 0x40000000u32,
            TARGET_LONG = 0x80000000u32,
        });
        crate :: c_enum ! (ExAtkComboFlags2 : u32 {
            AFTER_WP_ANIM = 0x8u32,
            AFTER_WP_ANIM_S = 0x4u32,
            ANYINPUT_M = 0x8000u32,
            BATTING_M = 0x2u32,
            BTLWAIT2 = 0x100000u32,
            CALL_SE = 0x40000000u32,
            CAMFAR = 0x20000000u32,
            CAM_INTER = 0x4000u32,
            CHARGE = 0x100u32,
            CHASE = 0x1000u32,
            CHS_BLEND_UD = 0x400u32,
            CHS_Y_B = 0x800u32,
            EFF_CLEAR = 0x80000000u32,
            EFF_NO_LOOP = 0x10000000u32,
            EM_LOOP = 0x4000000u32,
            GUN = 0x200u32,
            HOMING = 0x80000u32,
            LOCK_AS_LAND = 0x20000u32,
            NO_ADJ_F = 0x1u32,
            NO_BTLWAIT = 0x200000u32,
            NO_SEARCH = 0x800000u32,
            None = 0x0u32,
            OFFSET = 0x10u32,
            OFF_WEP_L = 0x20u32,
            ON_NO_HIT_BR = 0x8000000u32,
            PARTS_KEEP = 0x40000u32,
            ROTX0 = 0x2000u32,
            SOFT_CHASE = 0x10000u32,
            SUB = 0x40u32,
            WAIT_I0 = 0x80u32,
            WP_ANIM = 0x2000000u32,
            WP_OFF = 0x400000u32,
        });
        crate :: c_enum ! (ExLockOnMode : u32 {
            DisabledMaybe = 0x2u32,
            Enemy = 0x0u32,
            NPC = 0x3u32,
            PartnerMaybe = 0x1u32,
        });
    }
    pub mod cModelWork {
        pub mod Camera {
            crate :: c_enum ! (CameraAccType : u32 {
                EaseIn = 0x1u32,
                EaseInOut = 0x3u32,
                EaseOut = 0x2u32,
                Linear = 0x0u32,
            });
            crate :: c_enum ! (CameraMode : u32 {
                CAM_MODE_AIR_PATH_BOSS = 0x8u32,
                CAM_MODE_ANIMAL_DASH = 0x28u32,
                CAM_MODE_BEHIND_FREE_SHOOTING = 0x1du32,
                CAM_MODE_COASTER_RIDE = 0x1eu32,
                CAM_MODE_EM0030_SPIN = 0x23u32,
                CAM_MODE_EM1100_BATTLE = 0xau32,
                CAM_MODE_EM1100_PAIR = 0x20u32,
                CAM_MODE_EM1100_SINGLE = 0x1fu32,
                CAM_MODE_ENTITY_BONE = 0x21u32,
                CAM_MODE_FAR_LOCK_ON = 0x7u32,
                CAM_MODE_FISHING = 0x25u32,
                CAM_MODE_FISHING_LOCK_ON = 0x26u32,
                CAM_MODE_FISHING_LOCK_ON_FAR = 0x27u32,
                CAM_MODE_FLIGHT_UNIT = 0x1cu32,
                CAM_MODE_FLIGHT_UNIT_EM4000 = 0x18u32,
                CAM_MODE_FLIGHT_UNIT_FOLLOW_PITCH = 0x16u32,
                CAM_MODE_FLIGHT_UNIT_LOCK_ON = 0x17u32,
                CAM_MODE_FOLLOW = 0x0u32,
                CAM_MODE_FREE_SHOOTING = 0x1bu32,
                CAM_MODE_HACKING = 0x22u32,
                CAM_MODE_HACKING_ENTER = 0xcu32,
                CAM_MODE_HACKING_EXIT = 0xdu32,
                CAM_MODE_HAP_OFFSET = 0x2u32,
                CAM_MODE_HAP_PATH = 0x3u32,
                CAM_MODE_LOCK_ON = 0x1u32,
                CAM_MODE_MAIN_MENU = 0x2cu32,
                CAM_MODE_POD_SEARCH = 0xbu32,
                CAM_MODE_SHOOTING = 0xeu32,
                CAM_MODE_SHOOTING_BEHIND_BOOST = 0x13u32,
                CAM_MODE_SHOOTING_BEHIND_FIXED = 0x12u32,
                CAM_MODE_SHOOTING_CHANGE = 0x14u32,
                CAM_MODE_SHOOTING_QUATER_FIXED = 0xfu32,
                CAM_MODE_SHOOTING_SIDE_FIXED = 0x11u32,
                CAM_MODE_SHOOTING_TOP_FALL = 0x15u32,
                CAM_MODE_SHOOTING_TOP_FIXED = 0x10u32,
                CAM_MODE_VS = 0x4u32,
                CAM_MODE_VS_EM5000 = 0x5u32,
                CAM_MODE_VS_TOWER_TOP = 0x6u32,
            });
            crate :: c_enum ! (CameraShakeFlags : u32 {
                ACTIVE = 0x1u32,
                AMPLITUDE_VAL_MODE = 0x3u32,
                DURATION_VAL_MODE = 0x8u32,
                TICKED_SINCE_START = 0x10u32,
            });
            #[allow(non_upper_case_globals)]
            impl CameraShakeFlags {
                #[deprecated(note = "renamed to TICKED_SINCE_START")]
                pub const PROCCESSED_THIS_FRAME: Self = Self::TICKED_SINCE_START;
            }
            crate :: c_enum ! (CameraState : u32 {
                CAMERA_STATE_ANIMATING = 0x2u32,
                CAMERA_STATE_IDLE = 0x0u32,
                CAMERA_STATE_MOVING = 0x1u32,
                CAMERA_STATE_RESET = 0x4u32,
            });
            #[allow(non_upper_case_globals)]
            impl CameraState {
                #[deprecated(note = "renamed to CAMERA_STATE_RESET")]
                pub const CAMERA_STATE_4: Self = Self::CAMERA_STATE_RESET;
            }
            crate :: c_enum ! (EulerOrder : u32 {
                XYZ = 0x0u32,
                XZY = 0x3u32,
                YXZ = 0x1u32,
                YZX = 0x4u32,
                ZXY = 0x2u32,
                ZYX = 0x5u32,
            });
            crate :: c_enum ! (FreecamMenuMode : u32 {
                MENU_CAMERA_MODE = 0x0u32,
                MENU_FOV = 0x1u32,
                MENU_ROLL = 0x2u32,
                MENU_TEST_SPHERE = 0x3u32,
            });
            crate :: c_enum ! (FreecamMode : u32 {
                FOV_AND_ROLL = 0x2u32,
                MOVE_AND_TRACK = 0x0u32,
                MOVE_ONLY = 0x1u32,
            });
        }
        crate :: c_enum ! (DXGI_FORMAT : u32 {
            DXGI_FORMAT_420_OPAQUE = 0x6au32,
            DXGI_FORMAT_A4B4G4R4_UNORM = 0xbfu32,
            DXGI_FORMAT_A8P8 = 0x72u32,
            DXGI_FORMAT_A8_UNORM = 0x41u32,
            DXGI_FORMAT_AI44 = 0x6fu32,
            DXGI_FORMAT_R10G10B10A2_UNORM = 0x18u32,
            DXGI_FORMAT_R11G11B10_FLOAT = 0x1au32,
            DXGI_FORMAT_R16G16B16A16_FLOAT = 0xau32,
            DXGI_FORMAT_R16G16_FLOAT = 0x22u32,
            DXGI_FORMAT_R16_FLOAT = 0x36u32,
            DXGI_FORMAT_R32G32B32A32_FLOAT = 0x2u32,
            DXGI_FORMAT_R32G32B32A32_TYPELESS = 0x1u32,
            DXGI_FORMAT_R32G32_FLOAT = 0x10u32,
            DXGI_FORMAT_R32_FLOAT = 0x29u32,
            DXGI_FORMAT_R8G8B8A8_UNORM = 0x1cu32,
            DXGI_FORMAT_R8G8B8A8_UNORM_SRGB = 0x1du32,
            DXGI_FORMAT_R8_UNORM = 0x3du32,
            DXGI_FORMAT_UNKNOWN = 0x0u32,
        });
        crate :: c_enum ! (TextureDimension : u32 {
            TEXTURE_DIMENSION_CUBEMAP = 0x2u32,
        });
        crate :: c_enum ! (cMaterialDrawRecordFlag : u32 {
            CASTS_SHADOW = 0x1u32,
            PARAMS_ANIMATED = 0x1000u32,
            SETUP_PENDING = 0x4000u32,
            TEXTURES_DIRTY = 0x2000u32,
        });
        crate :: c_enum ! (cMesh2InfoFlag : u32 {
            DITHER_PATTERN = 0x100u32,
            FRUSTUM_CULLING = 0x8u32,
            HAS_VELOCITY = 0x4u32,
            LOD_CHANGED = 0x40u32,
            PER_MESH_GROUP_DATA = 0x80u32,
            PER_MESH_INSTANCES = 0x40000000u32,
            SKINNING_ENABLED = 0x2u32,
            SKINNING_UPLOADED = 0x20000000u32,
            USE_CULL_AABB = 0x10u32,
        });
        crate :: c_enum ! (eMaterialTextureType : u32 {
            AlbedoMap = 0x0u32,
            AlbedoMap2 = 0x1u32,
            AlbedoMap3 = 0x2u32,
            CurvatureMap = 0xbu32,
            DetailNormalMap = 0x6u32,
            EnvMap = 0x7u32,
            IrradianceMap = 0xdu32,
            LUT = 0xau32,
            LightMap = 0xcu32,
            MaskMap = 0x8u32,
            MaskMap2 = 0x9u32,
            NormalMap = 0x3u32,
            NormalMap2 = 0x4u32,
            NormalMap3 = 0x5u32,
        });
        crate :: c_enum ! (enum_1 : u8 {
            TEXTURE_DIMENSION_CUBEMAP = 0x2u8,
        });
        crate :: c_enum ! (enum_cmw : u8 {
            TEXTURE_DIMENSION_CUBEMAP = 0x2u8,
        });
    }
    pub mod CharaterController {
        crate :: c_enum ! (CCFlags : u32 {
            Dash = 0x80u32,
            HeavyAttack = 0x2u32,
            Interact = 0x8u32,
            Jump = 0x4u32,
            LightAttack = 0x1u32,
            LockOn = 0x20u32,
            NextPod = 0x200u32,
            PodProgram = 0x10u32,
            PrevPod = 0x400u32,
            Shoot = 0x40u32,
            SwitchWs = 0x100u32,
        });
        crate :: c_enum ! (GamePadButton : u32 {
            PAD_A_CROSS = 0x10u32,
            PAD_BACK = 0x200u32,
            PAD_B_CIRCLE = 0x20u32,
            PAD_DOWN = 0x4u32,
            PAD_L3 = 0x1000u32,
            PAD_LB_L1 = 0x400u32,
            PAD_LEFT = 0x1u32,
            PAD_LSTICK_DOWN = 0x80000u32,
            PAD_LSTICK_DOWN_LEFT = 0x4000000u32,
            PAD_LSTICK_DOWN_RIGHT = 0x8000000u32,
            PAD_LSTICK_LEFT = 0x10000u32,
            PAD_LSTICK_RIGHT = 0x20000u32,
            PAD_LSTICK_UP = 0x40000u32,
            PAD_LSTICK_UP_LEFT = 0x1000000u32,
            PAD_LSTICK_UP_RIGHT = 0x2000000u32,
            PAD_LT_L2 = 0x800u32,
            PAD_R3 = 0x8000u32,
            PAD_RB_R1 = 0x2000u32,
            PAD_RIGHT = 0x2u32,
            PAD_RSTICK_DOWN = 0x800000u32,
            PAD_RSTICK_LEFT = 0x100000u32,
            PAD_RSTICK_RIGHT = 0x200000u32,
            PAD_RSTICK_UP = 0x400000u32,
            PAD_RT_R2 = 0x4000u32,
            PAD_START = 0x100u32,
            PAD_UP = 0x8u32,
            PAD_X_SQUARE = 0x40u32,
            PAD_Y_TRIANGLE = 0x80u32,
        });
        #[allow(non_upper_case_globals)]
        impl GamePadButton {
            #[deprecated(note = "renamed to PAD_LSTICK_DOWN_LEFT")]
            pub const PAD_LSTICK_DIR_2: Self = Self::PAD_LSTICK_DOWN_LEFT;
            #[deprecated(note = "renamed to PAD_LSTICK_DOWN_RIGHT")]
            pub const PAD_LSTICK_DIR_3: Self = Self::PAD_LSTICK_DOWN_RIGHT;
            #[deprecated(note = "renamed to PAD_LSTICK_UP_LEFT")]
            pub const PAD_LSTICK_DIR_0: Self = Self::PAD_LSTICK_UP_LEFT;
            #[deprecated(note = "renamed to PAD_LSTICK_UP_RIGHT")]
            pub const PAD_LSTICK_DIR_1: Self = Self::PAD_LSTICK_UP_RIGHT;
        }
        crate :: c_enum ! (HeldFlags : u32 {
            Dash = 0x80u32,
            Heavy = 0x2u32,
            Jump = 0x4u32,
            Light = 0x1u32,
            LockOn = 0x20u32,
            PodProgram = 0x10u32,
            Shooting = 0x40u32,
            Use = 0x8u32,
        });
        crate :: c_enum ! (InputIndex : u32 {
            Dash = 0x6u32,
            Heavy = 0x0u32,
            Interact = 0x2u32,
            Jump = 0x3u32,
            Light = 0x1u32,
            LockOn = 0x4u32,
            NextPod = 0xbu32,
            PodProgram = 0x5u32,
            PrevPod = 0xcu32,
            ResetCamera = 0x8u32,
            Self_Destruct = 0x9u32,
            Shoot = 0x7u32,
            ShortcutMenu = 0xfu32,
            SwitchWs = 0xau32,
            SystemMenu = 0xeu32,
            ToggleLight = 0x10u32,
            Unmapped = 0xffffffffu32,
            UseItems = 0xdu32,
        });
        crate :: c_enum ! (MenuInputDevice : u32 {
            DEVICE_CHANGED = 0x40000000u32,
            DEVICE_GAMEPAD = 0x80000000u32,
            DEVICE_MOUSE_ACTIVATED = 0x10000000u32,
            DEVICE_MOUSE_POINTER = 0x20000000u32,
        });
        crate :: c_enum ! (MenuInputLatch : u32 {
            LATCH_HORIZONTAL = 0x40000000u32,
            LATCH_PAGE = 0x20000000u32,
            LATCH_VERTICAL = 0x80000000u32,
        });
        crate :: c_enum ! (MenuInputTrigger : u32 {
            TRIGGER_PRESS = 0x1u32,
            TRIGGER_REPEAT = 0x0u32,
        });
    }
    crate :: c_enum ! (AttackShapeType : u32 {
        BOX = 0x2u32,
        CAPSULE = 0x1u32,
        SPHERE = 0x0u32,
    });
    crate :: c_enum ! (DamageTypeFlags : u32 {
        BULLET_MAYBE = 0x400u32,
        FLAG_0x4000 = 0x4000u32,
        TRAIT_0x10 = 0x20u32,
        TRAIT_0xe = 0x200u32,
        TRAIT_0xf = 0x2u32,
        TRAIT_1 = 0x1u32,
        TRAIT_10 = 0x80u32,
        TRAIT_2 = 0x40u32,
        TRAIT_4 = 0x4u32,
        TRAIT_5 = 0x10u32,
    });
    crate :: c_enum ! (DmgWkDamageType : u32 {
        BIG = 0x9u32,
        BIGBLOW = 0x10u32,
        BIG_D = 0xbu32,
        BIG_L = 0xdu32,
        BIG_R = 0xcu32,
        BIG_U = 0xau32,
        BLOW = 0xeu32,
        BOUND = 0x17u32,
        BOUNDBLOW = 0x11u32,
        GUN = 0x18u32,
        NO_M = 0x1u32,
        NO_R = 0x0u32,
        PRESS = 0x16u32,
        QUAKE = 0x1du32,
        RAPID = 0x2u32,
        SMALL = 0x3u32,
        SMALL_D = 0x5u32,
        SMALL_L = 0x7u32,
        SMALL_P = 0x8u32,
        SMALL_R = 0x6u32,
        SMALL_U = 0x4u32,
        S_BLOW = 0x12u32,
        TUGS = 0x1cu32,
        TYPE_0x19 = 0x19u32,
        TYPE_0x1a = 0x1au32,
        TYPE_0x1e = 0x1eu32,
        TYPE_0x1f = 0x1fu32,
        UPPER = 0x13u32,
        UPPERS = 0x14u32,
    });
    #[allow(non_upper_case_globals)]
    impl DmgWkDamageType {
        #[deprecated(note = "renamed to BIG")]
        pub const TYPE_9: Self = Self::BIG;
        #[deprecated(note = "renamed to BIG_D")]
        pub const TYPE_b: Self = Self::BIG_D;
        #[deprecated(note = "renamed to BIG_L")]
        pub const TYPE_d: Self = Self::BIG_L;
        #[deprecated(note = "renamed to BIG_R")]
        pub const TYPE_c: Self = Self::BIG_R;
        #[deprecated(note = "renamed to BIG_U")]
        pub const TYPE_10: Self = Self::BIG_U;
        #[deprecated(note = "renamed to BLOW")]
        pub const TYPE_e: Self = Self::BLOW;
        #[deprecated(note = "renamed to BOUNDBLOW")]
        pub const TYPE_0x11: Self = Self::BOUNDBLOW;
        #[deprecated(note = "renamed to GUN")]
        pub const TYPE_0x18: Self = Self::GUN;
        #[deprecated(note = "renamed to PRESS")]
        pub const TYPE_0x16: Self = Self::PRESS;
        #[deprecated(note = "renamed to RAPID")]
        pub const TYPE_2: Self = Self::RAPID;
        #[deprecated(note = "renamed to UPPER")]
        pub const TYPE_0x13: Self = Self::UPPER;
        #[deprecated(note = "renamed to UPPERS")]
        pub const TYPE_0x14: Self = Self::UPPERS;
    }
    crate :: c_enum ! (HitPrimType : u32 {
        AABB = 0x6u32,
        CAPSULE = 0x5u32,
        PLANE = 0x2u32,
        POINT = 0x0u32,
        SEGMENT = 0x1u32,
        SPHERE = 0x3u32,
        TRIANGLE = 0x4u32,
    });
    crate :: c_enum ! (HitboxShape : u32 {
        Box = 0x2u32,
        Capsule = 0x1u32,
        Sphere = 0x0u32,
    });
    crate :: c_enum ! (MouseButton : u32 {
        Left = 0x1u32,
        Middle = 0x4u32,
        Right = 0x2u32,
    });
    crate :: c_enum ! (PhaseJumpTransitionType : u32 {
        FadeOutOnly = 0x7u32,
        FadeOutOnly_HackingGlitch = 0x8u32,
        HackingFadeIn = 0x3u32,
        HackingFadeOut = 0x4u32,
        HackingGlitchIn = 0x6u32,
        HackingGlitchOut = 0x5u32,
        LongLoadingBoot = 0x1u32,
        NoLoadingBoot = 0x2u32,
        ShortLoadingBoot = 0x0u32,
    });
    crate :: c_enum ! (SAP_Flags : u32 {
        IS_INSERTED = 0x0u32,
        IS_MAX_ENDPOINT = 0x20u32,
        IS_MIN_ENDPOINT = 0x10u32,
    });
}
pub mod UI {
    pub mod MainMenuTabs {
        crate :: c_enum ! (MainMenuTab : u32 {
            Items = 0x2u32,
            Map = 0x0u32,
            Quest = 0x1u32,
            Shop = 0xeu32,
            SkillMenu = 0x4u32,
            SystemMenu = 0x6u32,
            UINetworkMenuManager = 0xcu32,
            UnitData = 0x5u32,
            Weapon = 0x3u32,
        });
        crate :: c_enum ! (QuestMenuState : u32 {
            STATE_DISPLAYING_DETAILS = 0x4u32,
            STATE_HANDLING_COMPLETED = 0x5u32,
            STATE_HANDLING_REWARDS = 0x6u32,
            STATE_INIT_OR_CLEAR = 0x0u32,
            STATE_POPULATING_QUEST_LIST = 0x2u32,
            STATE_WAITING_FOR_TAB_SELECTION = 0x1u32,
        });
        crate :: c_enum ! (UIDataMenuCategory : u32 {
            ARCHIVE = 0x0u32,
            ENEMY = 0x1u32,
            FISH = 0x5u32,
            NOVEL = 0x6u32,
            PICTURE_BOOK = 0x4u32,
            TUTORIAL = 0x2u32,
            WEAPON_STORY = 0x3u32,
        });
        crate :: c_enum ! (UIDataMenuTab : u32 {
            ARCHIVE = 0x4u32,
            CATEGORY_SELECT = 0x3u32,
            CURRENT_TAB = 0xffffffffu32,
            DATA_DELETE_EVENT = 0xbu32,
            ENEMY = 0x5u32,
            FISH = 0x9u32,
            INIT = 0x0u32,
            NOVEL = 0xau32,
            PICTURE_BOOK = 0x8u32,
            TOP_TAB_BAR = 0x2u32,
            TUTORIAL = 0x6u32,
            WEAPON_STORY = 0x7u32,
        });
    }
    pub mod Layer {
        crate :: c_enum ! (UILayerFlags : u32 {
            AnimateColor = 0x100000u32,
            AnimateRotation = 0x4000000u32,
            AnimateScale = 0x800000u32,
            AnimateTranslation = 0x20000000u32,
            IgnoreParentColor = 0x200000u32,
            IgnoreParentRotation = 0x8000000u32,
            IgnoreParentScale = 0x1000000u32,
            IgnoreParentTranslation = 0x40000000u32,
            RandomColor = 0x80000u32,
            RandomRotation = 0x2000000u32,
            RandomScale = 0x400000u32,
            RandomTranslation = 0x10000000u32,
            Visible = 0x80000000u32,
        });
        #[allow(non_upper_case_globals)]
        impl UILayerFlags {
            #[deprecated(note = "renamed to IgnoreParentColor")]
            pub const Color_Inherit: Self = Self::IgnoreParentColor;
        }
    }
    pub mod Extend {
        crate :: c_enum ! (UIEx1011Mode : u32 {
            SHIFT_BACKGROUND = 0x1u32,
            SHIFT_IMAGE = 0x0u32,
        });
        crate :: c_enum ! (cUIExt1000RenderMode : u32 {
            BLUR_LAYER = 0x1u32,
            DEFAULT = 0x0u32,
            FIRST_CAPTURE = 0x2u32,
        });
    }
    pub mod LoadingUI {
        crate :: c_enum ! (UILoadingBgFadeState : u32 {
            FADE_IN = 0x1u32,
            FADE_OUT = 0x0u32,
        });
        crate :: c_enum ! (UILoadingLogoState : u32 {
            HIDDEN = 0x0u32,
            VISIBLE = 0x1u32,
        });
        crate :: c_enum ! (UILoadingPhase : u32 {
            COMPLETE = 0x4u32,
            DELAY = 0x3u32,
            INIT = 0x0u32,
            LOADING_PARTS = 0x1u32,
            PARTS_DONE = 0x2u32,
        });
        crate :: c_enum ! (UILoadingType : u32 {
            TYPE_DEFAULT = 0x1u32,
            TYPE_NORMAL = 0x0u32,
            TYPE_SAVE = 0x2u32,
        });
    }
    crate :: c_enum ! (Achievement_ALL : u32 {
        ____ = 0x62u32,
        A_New_Battle_Begins = 0xau32,
        A_Round_by_the_Pond = 0x27u32,
        A_Scanner_apos_s_Power = 0x1fu32,
        Animal_Rider = 0x26u32,
        Beautiful_World = 0x11u32,
        Cherish_Our_Resources = 0x14u32,
        Chip_Collector = 0x19u32,
        Come_Take_a_Look = 0x2bu32,
        Creation_and_Insurrection = 0x4u32,
        Crime_and_Punishment = 0xfu32,
        Desire_Without_Emotion = 0x25u32,
        Destruction_is_My_Job = 0x18u32,
        Farewell_Pascal = 0xdu32,
        Fighting_apos_s_Not_My_Thing = 0x1eu32,
        Final_Wish = 0xbu32,
        First_Errand = 0x15u32,
        Harvest_King = 0x23u32,
        Information_Master = 0x17u32,
        Inorganic_Blade = 0x1cu32,
        Iron_Soul = 0x8u32,
        It_apos_s_a_Healthy_Baby_Boy = 0x2u32,
        Justice = 0xeu32,
        Leaving_for_the_New_World = 0x10u32,
        Lunar_Tear = 0x2eu32,
        Machines_vs__Machines = 0x20u32,
        Naughty_Children = 0x2cu32,
        Not_That_I_Mind___ = 0x2au32,
        One_Battle_Ends = 0x9u32,
        Pod_Hunter = 0x24u32,
        Resuscitated_Body = 0x0u32,
        Ruler_of_the_Deep = 0x6u32,
        Ruler_of_the_Skies = 0x22u32,
        Supreme_Support_Weapons = 0x1du32,
        The_Circle_of_Death = 0x13u32,
        The_Mechanical_Kingdom = 0x5u32,
        The_Mercenary = 0x16u32,
        The_Minds_That_Emerged = 0x12u32,
        The_Power_of_Hate = 0x21u32,
        Those_Who_Love_Humans = 0x7u32,
        Tools_of_the_Trade = 0x1bu32,
        Transcendent_Being = 0x2du32,
        Treacherous_Blade = 0xcu32,
        Vestiges_of_Prosperity = 0x1u32,
        Wait_Don_apos_t_Kill_Me = 0x28u32,
        We_Await_Your_Next_Visit = 0x3u32,
        Weapons_Maniac = 0x1au32,
        What_Are_You_Doing_ = 0x29u32,
    });
    crate :: c_enum ! (Achievement_BUYABLE : u32 {
        ____ = 0x63u32,
        A_Round_by_the_Pond = 0x13u32,
        A_Scanner_apos_s_Power = 0xbu32,
        Animal_Rider = 0x12u32,
        Cherish_Our_Resources = 0x0u32,
        Chip_Collector = 0x5u32,
        Come_Take_a_Look = 0x16u32,
        Desire_Without_Emotion = 0x11u32,
        Destruction_is_My_Job = 0x4u32,
        Fighting_apos_s_Not_My_Thing = 0xau32,
        First_Errand = 0x1u32,
        Harvest_King = 0xfu32,
        Information_Master = 0x3u32,
        Inorganic_Blade = 0x8u32,
        Lunar_Tear = 0x1au32,
        MAX_ACHIEVEMENTS = 0x2fu32,
        Machines_vs__Machines = 0xcu32,
        Naughty_Children = 0x18u32,
        Not_That_I_Mind___ = 0x17u32,
        Pod_Hunter = 0x10u32,
        Ruler_of_the_Skies = 0xeu32,
        Supreme_Support_Weapons = 0x9u32,
        The_Mercenary = 0x2u32,
        The_Power_of_Hate = 0xdu32,
        Tools_of_the_Trade = 0x7u32,
        Transcendent_Being = 0x19u32,
        Wait_Don_apos_t_Kill_Me_or_start_Non_minus_buyable = 0x14u32,
        Weapons_Maniac = 0x6u32,
        What_Are_You_Doing_ = 0x15u32,
    });
    crate :: c_enum ! (ArchiveViewMode : u32 {
        CLOSING = 0x4u32,
        HACKING_CARD = 0x2u32,
        HACKING_DIRECTION = 0x3u32,
        NONE = 0x0u32,
        SUBQUEST_IMAGE = 0x1u32,
    });
    crate :: c_enum ! (ButtonGlyphType : u32 {
        GLYPH_CANCEL = 0x1u32,
        GLYPH_CONFIRM = 0x0u32,
        GLYPH_LB = 0x4u32,
        GLYPH_LT = 0x6u32,
        GLYPH_MENU = 0x8u32,
        GLYPH_RB = 0x5u32,
        GLYPH_X = 0x3u32,
        GLYPH_Y = 0x2u32,
    });
    crate :: c_enum ! (ButtonHelpPartIndex : u32 {
        PART_BACKGROUND = 0x50u32,
        PART_HELP_TEXT = 0x1u32,
        PART_ICON_2 = 0x15u32,
        PART_ICON_3 = 0x1fu32,
        PART_ICON_4 = 0x29u32,
        PART_ICON_GROUP_1 = 0xau32,
        PART_ICON_GROUP_2 = 0x14u32,
        PART_ICON_GROUP_3 = 0x1eu32,
        PART_ICON_GROUP_4 = 0x28u32,
        PART_ICON_PRIMARY = 0xbu32,
    });
    crate :: c_enum ! (ButtonHelpType : u32 {
        HELP_CANCEL = 0x2u32,
        HELP_CANCEL_2 = 0xau32,
        HELP_CONFIRM = 0x0u32,
        HELP_CONFIRM_2 = 0x9u32,
        HELP_CONFIRM_3 = 0xcu32,
        HELP_CONFIRM_4 = 0xeu32,
        HELP_CONFIRM_5 = 0x11u32,
        HELP_CONFIRM_6 = 0x12u32,
        HELP_CONFIRM_7 = 0x15u32,
        HELP_CONFIRM_ALT = 0x6u32,
        HELP_DPAD_FULL = 0x14u32,
        HELP_DPAD_NAVIGATE = 0x1u32,
        HELP_DPAD_NAVIGATE_2 = 0xfu32,
        HELP_DPAD_UP_LEFT = 0x10u32,
        HELP_KB_0x1000 = 0x5u32,
        HELP_LT_SCROLL = 0x3u32,
        HELP_MENU = 0x4u32,
        HELP_MENU_ALT = 0xbu32,
        HELP_MOUSE_LEFT = 0x7u32,
        HELP_MOUSE_RIGHT = 0x8u32,
        HELP_RB_OR_TAB = 0x13u32,
        HELP_TAB = 0xdu32,
    });
    crate :: c_enum ! (DialogResult : u32 {
        DIALOG_RESULT_NO = 0x2u32,
        DIALOG_RESULT_NONE = 0x0u32,
        DIALOG_RESULT_OK = 0x3u32,
        DIALOG_RESULT_YES = 0x1u32,
    });
    crate :: c_enum ! (GlyphType : u32 {
        COLOR = 0x6u32,
        ICON = 0x3u32,
        NONE = 0x0u32,
        NORMAL = 0x1u32,
        SYMBOL = 0x5u32,
        _10 = 0xau32,
        _2 = 0x2u32,
        _7 = 0x7u32,
        _8 = 0x8u32,
        _9 = 0x9u32,
    });
    crate :: c_enum ! (HackingFilter : u32 {
        LVL1 = 0x11u32,
        LVL2 = 0x12u32,
        LVL3 = 0x13u32,
        LVL4 = 0x14u32,
        LVL5 = 0x17u32,
        MONO = 0x16u32,
        RESET = 0x10u32,
    });
    crate :: c_enum ! (HudSkill : u32 {
        Control = 0xau32,
        DamageValues = 0x8u32,
        EnemyData = 0x2u32,
        ExpGauge = 0x6u32,
        FishingSpots = 0xbu32,
        HpGauge = 0x0u32,
        ItemScan = 0xcu32,
        MiniMap = 0x5u32,
        Objectives = 0x9u32,
        SavePoints = 0x7u32,
        SkillGauge = 0x3u32,
        SoundWaves = 0x1u32,
        TextLog = 0x4u32,
    });
    crate :: c_enum ! (IconType : u32 {
        DefaultNPCIcon = 0x1u32,
        ItemIcon = 0x3u32,
        MainQuestDiamondOnlyIcon = 0x11u32,
        MainQuestDone = 0xau32,
        NoneIcon = 0xffffffffu32,
        Quest_Icon = 0x2u32,
        QuestDone = 0x0u32,
        Shop1Icon = 0x4u32,
        Shop2Icon = 0x5u32,
        Shop3Icon = 0x6u32,
        TalkNPCIcon = 0xfu32,
        UnknownIcon = 0x10u32,
    });
    crate :: c_enum ! (KBMKeyCode : u32 {
        KBM_MOUSE_CLICK = 0x4000u32,
        KBM_MOUSE_LEFT = 0x96u32,
        KBM_MOUSE_MIDDLE = 0x1000u32,
        KBM_MOUSE_RIGHT = 0x97u32,
        KBM_PAGE_DOWN = 0xb7u32,
        KBM_PAGE_UP = 0xb6u32,
        KBM_SCROLL_WHEEL = 0x800u32,
        KBM_TAB = 0x9u32,
        KBM_UNKNOWN_80 = 0x80u32,
        KBM_UNKNOWN_B8 = 0xb8u32,
    });
    crate :: c_enum ! (KeyboardLayout : u32 {
        Azerty = 0x1u32,
        Qwerty = 0x0u32,
        Qwertz = 0x2u32,
    });
    crate :: c_enum ! (LayerType : u32 {
        _9GD = 0x2u32,
        IMG = 0x1u32,
        LOC = 0x0u32,
        MSG = 0x3u32,
        MSK = 0x6u32,
        STR = 0x4u32,
        TXT = 0x5u32,
    });
    crate :: c_enum ! (NoiseFilterLevel : u32 {
        LVL0 = 0x0u32,
        LVL1 = 0x1u32,
        LVL2 = 0x2u32,
        LVL3 = 0x3u32,
        LVL4 = 0x4u32,
    });
    crate :: c_enum ! (OptionCategory : u32 {
        Camera = 0x2u32,
        Game = 0x1u32,
        Graphics = 0x3u32,
        Language = 0x0u32,
        Other = 0x5u32,
        Sound = 0x4u32,
    });
    crate :: c_enum ! (OptionId : u32 {
        AmbientOcclusion = 0x24u32,
        AntiAliasing = 0x1fu32,
        AudioOutput = 0x28u32,
        BackgroundPlay = 0x7u32,
        BackgroundSound = 0x29u32,
        Brightness = 0x19u32,
        CameraDistanceCombat = 0xdu32,
        CameraDistanceStandard = 0xcu32,
        CameraFreeEnemyTracking = 0x11u32,
        CameraHorizontalAutoAdjust = 0xfu32,
        CameraHorizontalOrientation = 0x8u32,
        CameraHorizontalRotationSpeed = 0xau32,
        CameraLockedEnemyTracking = 0x13u32,
        CameraPursuitSpeed = 0x12u32,
        CameraReset = 0x18u32,
        CameraVerticalAutoAdjust = 0x10u32,
        CameraVerticalOrientation = 0x9u32,
        CameraVerticalRotationSpeed = 0xbu32,
        CameraZoomSpeed = 0xeu32,
        Difficulty = 0x3u32,
        DisplayAdapter = 0x1bu32,
        DynamicResolutionMin = 0x2eu32,
        EffectsQuality = 0x23u32,
        GlobalIllumination = 0x2fu32,
        GraphicsPreset = 0x1eu32,
        KeyboardLayout = 0x2u32,
        MapHorizontalControls = 0x15u32,
        MapLeftStickControls = 0x17u32,
        MapVerticalControls = 0x16u32,
        MinimapRotation = 0x5u32,
        MotionBlur = 0x21u32,
        MusicVolume = 0x25u32,
        PartnerCombatStyle = 0x4u32,
        ResetAll = 0x2cu32,
        Resolution = 0x1au32,
        ShadowQuality = 0x22u32,
        SoundEffectVolume = 0x26u32,
        Suicide = 0x2au32,
        TextLanguage = 0x1u32,
        TextureQuality = 0x20u32,
        UnusedSlot = 0x30u32,
        Upscaling = 0x2du32,
        VSync = 0x1du32,
        Vibration = 0x6u32,
        VoiceEffectLevel = 0x2bu32,
        VoiceLanguage = 0x0u32,
        VoiceVolume = 0x27u32,
        WindowMode = 0x1cu32,
    });
    crate :: c_enum ! (OptionMenuRecordEvent : u32 {
        Cancel = 0x1u32,
        Decide = 0x0u32,
        Down = 0x3u32,
        Left = 0x4u32,
        Right = 0x5u32,
        Up = 0x2u32,
    });
    crate :: c_enum ! (OptionWidgetType : u32 {
        Button = 0x3u32,
        List = 0x0u32,
        ScrollList = 0x2u32,
        Slider = 0x1u32,
    });
    crate :: c_enum ! (PollutionGaugeLevel : u32 {
        INACTIVE = 0xffffffffu32,
        LV1 = 0x0u32,
        LV2 = 0x1u32,
        LV3 = 0x2u32,
        LV4 = 0x3u32,
        LV5 = 0x4u32,
        LV6 = 0x5u32,
        LV7 = 0x6u32,
    });
    crate :: c_enum ! (RandomChannel : u8 {
        CHANNEL_RGB_ALPHA = 0xbu8,
        CHANNEL_RGB_B = 0xau8,
        CHANNEL_RGB_G = 0x9u8,
        CHANNEL_RGB_R = 0x8u8,
        CHANNEL_ROTATION_X = 0x3u8,
        CHANNEL_ROTATION_Y = 0x4u8,
        CHANNEL_ROTATION_Z = 0x5u8,
        CHANNEL_SCALE_X = 0x6u8,
        CHANNEL_SCALE_Y = 0x7u8,
        CHANNEL_TRANSLATION_X = 0x0u8,
        CHANNEL_TRANSLATION_Y = 0x1u8,
        CHANNEL_TRANSLATION_Z = 0x2u8,
        Unknown_13 = 0xcu8,
        Unknown_14 = 0xdu8,
        Unknown_15 = 0xeu8,
        Unknown_16 = 0xfu8,
    });
    crate :: c_enum ! (RouteType : u32 {
        A = 0x0u32,
        B = 0x1u32,
        C = 0x2u32,
        D = 0x3u32,
    });
    crate :: c_enum ! (SettingsMenuState : u32 {
        Active = 0x3u32,
        CloseStart = 0x7u32,
        Closing = 0x4u32,
        Finish = 0x5u32,
        Intro = 0x1u32,
        Open = 0x0u32,
        ResumeAfterRebuild = 0x2u32,
        Save = 0x8u32,
    });
    crate :: c_enum ! (SettingsMenuSubState : u32 {
        ButtonYesNo = 0x4u32,
        CategoryList = 0x0u32,
        DifficultyDialogs = 0xau32,
        DisplayConfirm = 0xbu32,
        ExecuteReset = 0x5u32,
        LeaveCategory = 0x9u32,
        OptionDialog = 0xcu32,
        Pulldown = 0x2u32,
        ResetDoneMessage = 0x6u32,
        RowList = 0x1u32,
        ScrollList = 0x8u32,
        Slider = 0x3u32,
        SliderClose = 0x7u32,
    });
    crate :: c_enum ! (ShopMenuMode : u32 {
        AchievementBuy = 0x5u32,
        Buy = 0x2u32,
        ChipFuse = 0x8u32,
        MaintenanceBuy = 0x7u32,
        Sell = 0x4u32,
        TopMenu = 0x1u32,
        UpgradePod = 0x6u32,
        UpgradeWeapon = 0x3u32,
    });
    crate :: c_enum ! (SpeakerIndex : u32 {
        NONE = 0xffffffffu32,
        a11s = 0xeu32,
        a2 = 0x6u32,
        a2b = 0x0u32,
        a4b = 0xdu32,
        a9s = 0x1u32,
        adam = 0xbu32,
        ane = 0x7u32,
        cmd = 0x2u32,
        default_ = 0xau32,
        eve = 0xcu32,
        op210 = 0x4u32,
        op60 = 0x5u32,
        pascal = 0x10u32,
        resistance = 0x8u32,
        resiwoman = 0x9u32,
    });
    crate :: c_enum ! (UIAnimState : u32 {
        DISABLED = 0x4u32,
        HIDDEN = 0x0u32,
        HIDING = 0x3u32,
        SHOWING = 0x1u32,
        VISIBLE = 0x2u32,
    });
    crate :: c_enum ! (UIAnimStateFlags : u32 {
        CLEAR_LOOP = 0x7fffffffu32,
        CLEAR_PAUSED = 0xbfffffffu32,
        LOOP = 0x80000000u32,
        PAUSED = 0x40000000u32,
    });
    #[allow(non_upper_case_globals)]
    impl UIAnimStateFlags {
        #[deprecated(note = "renamed to CLEAR_LOOP")]
        pub const CLEAR_REVERSED: Self = Self::CLEAR_LOOP;
        #[deprecated(note = "renamed to LOOP")]
        pub const REVERSE: Self = Self::LOOP;
    }
    crate :: c_enum ! (UIAnimTriggerFlags : u32 {
        EXPLICIT_TIME = 0x8u32,
        FORCE_LOOP = 0x1u32,
        NONE = 0x0u32,
        PAUSED = 0x2u32,
        START_FROM_END = 0x4u32,
    });
    #[allow(non_upper_case_globals)]
    impl UIAnimTriggerFlags {
        #[deprecated(note = "renamed to EXPLICIT_TIME")]
        pub const EXPLICIT_FRAME: Self = Self::EXPLICIT_TIME;
        #[deprecated(note = "renamed to FORCE_LOOP")]
        pub const FORCE_REVERSE: Self = Self::FORCE_LOOP;
    }
    crate :: c_enum ! (UIButtonHelpPartIndex : u32 {
        HELP_TEXT = 0x1u32,
        ICON_SLOT_1 = 0xbu32,
        ICON_SLOT_2 = 0x15u32,
        ICON_SLOT_2_GROUP = 0x14u32,
        ICON_SLOT_3_GROUP = 0x1eu32,
        ICON_SLOT_4 = 0x29u32,
        ICON_SLOT_4_GROUP = 0x28u32,
    });
    crate :: c_enum ! (UICtrlImplState : u32 {
        CREATED = 0x0u32,
        PARSED = 0x1u32,
        RELEASED = 0x2u32,
    });
    crate :: c_enum ! (UIGroupMask : u32 {
        Debug = 0x8000000u32,
        DialogPause = 0x2000000u32,
        Event = 0x40000000u32,
        Hacking = 0x10000000u32,
        MainScene = 0x4000000u32,
        Pause = 0x80000000u32,
        PauseImageView = 0x800000u32,
        PauseMenuOpening = 0x1000000u32,
        SoftEvent = 0x20000000u32,
    });
    #[allow(non_upper_case_globals)]
    impl UIGroupMask {
        #[deprecated(note = "renamed to Hacking")]
        pub const Gameplay: Self = Self::Hacking;
    }
    crate :: c_enum ! (UILoadEnableMask : u32 {
        LOAD_MESSAGES = 0x20000000u32,
        LOAD_TEXTURES = 0x40000000u32,
        MCD_REGISTRY = 0x80000000u32,
    });
    crate :: c_enum ! (UIMainState : u32 {
        ACTIVE_INPUT_HANDLING = 0x3u32,
        AWAITING_CONFIRMATION_DIALOG = 0x5u32,
        AWAITING_TRANSITION_OUT_COMPLETION = 0x7u32,
        BUILDING_MENU_ITEMS = 0x1u32,
        INITIALIZING = 0x0u32,
        POST_BUILD_AWAIT_INPUT_ENABLE = 0x2u32,
        PROCESSING_ITEM_ACTION = 0x4u32,
        STARTING_TRANSITION_OUT = 0x6u32,
    });
    crate :: c_enum ! (UIReadFlags : u32 {
        MCD_LOADED = 0x4u32,
        MCD_REGISTERED = 0x1u32,
        WTA_LOADED = 0x2u32,
    });
    crate :: c_enum ! (UIReadPhase : u32 {
        IDLE = 0x0u32,
        LOADED = 0x2u32,
        LOADING = 0x1u32,
    });
    crate :: c_enum ! (UIReadPlatform : u32 {
        _360 = 0x3u32,
        CAFE = 0x5u32,
        PC = 0x0u32,
        PS3 = 0x1u32,
        PS4 = 0x2u32,
        XONE = 0x4u32,
    });
    crate :: c_enum ! (UIReaderLoadState : u32 {
        ERROR = 0x3u32,
        LOADED = 0x2u32,
        LOADING = 0x1u32,
        NONE = 0x0u32,
    });
    crate :: c_enum ! (UIReaderStatus : u32 {
        NEEDS_LOAD = 0x3u32,
        NEEDS_SYNC = 0x2u32,
        NONE = 0x0u32,
        READY = 0x1u32,
    });
    crate :: c_enum ! (UIRenderExecuteState : u32 {
        ACTIVE = 0x3u32,
        CLEANUP = 0x4u32,
        DONE = 0x5u32,
        FAILED = 0x2u32,
        INIT = 0x0u32,
        LOADING = 0x1u32,
    });
    crate :: c_enum ! (UIWorkGlobalFlags : u32 {
        IGNORE_GLOBAL_MULTIPLIER = 0x40000000u32,
        IGNORE_GLOBAL_TINT = 0x20000000u32,
        KEEP_ON_CLEANUP = 0x80000000u32,
    });
    crate :: c_enum ! (UIWorkIconState : u32 {
        ALLOCATE_ICON = 0x2u32,
        HIDE_AND_CLEANUP = 0x5u32,
        SHOULD_SHOW = 0x0u32,
        WAIT_FOR_COMPLETE = 0x3u32,
    });
    crate :: c_enum ! (UIWorkMainState : u32 {
        IDLE = 0x0u32,
        LOADING = 0x1u32,
        UNLOADING = 0x2u32,
    });
    crate :: c_enum ! (UIWorkOverlayState : u32 {
        ALLOCATE_OVERLAY = 0x2u32,
        HIDE_AND_CLEANUP = 0x5u32,
        SHOULD_SHOW = 0x0u32,
        WAIT_FOR_COMPLETE = 0x3u32,
    });
    crate :: c_enum ! (UIWorkSubState : u32 {
        DONE = 0xau32,
        INIT_READER = 0x0u32,
        READER_LOAD = 0x1u32,
        READER_UNLOAD = 0x2u32,
        RESET_IDLE = 0x3u32,
    });
    crate :: c_enum ! (VisibilityFlags : u32 {
        FINISHED = 0x20000000u32,
        HUD_MASK = 0x4000000u32,
        IGNORE_FADE = 0x200000u32,
        LOADED = 0x80000000u32,
        OCCLUSION_FADE = 0x1000000u32,
        OCCLUSION_LATCH = 0x800000u32,
        OPTION_BIT19 = 0x80000u32,
        OPTION_BIT20 = 0x100000u32,
        POPUP_REQUEST = 0x400000u32,
        VISIBLE = 0x40000000u32,
        WRITEONLY_25 = 0x2000000u32,
        WRITEONLY_27 = 0x8000000u32,
        WRITEONLY_28 = 0x10000000u32,
    });
    crate :: c_enum ! (cRandomInterpolationMode : u8 {
        INTERP_CATMULL_ROM = 0x1u8,
        INTERP_LINEAR = 0x0u8,
        INTERP_STEP = 0x2u8,
    });
    crate :: c_enum ! (eUI : u32 {
        UI2BLast25D = 0xdfu32,
        UI2BLastFilter = 0xdeu32,
        UI2BWakeupSupport = 0x127u32,
        UIActionButtonFishing = 0x103u32,
        UIActionButtonLongPress = 0x96u32,
        UIActiveSkillGauge = 0x8fu32,
        UIAlert = 0x97u32,
        UIAllPurpose = 0xd6u32,
        UIAllPurpose_10 = 0xe2u32,
        UIAllPurpose_11 = 0x12du32,
        UIAllPurpose_11_GreenishOverlay = 0xe3u32,
        UIAllPurpose_12_DarkGreyOverlay = 0xeau32,
        UIAllPurpose_2 = 0xd7u32,
        UIAllPurpose_3 = 0xd8u32,
        UIAllPurpose_4 = 0xd9u32,
        UIAllPurpose_5 = 0xdau32,
        UIAllPurpose_6 = 0xdbu32,
        UIAllPurpose_7 = 0xdcu32,
        UIAllPurpose_8_Grey = 0xe0u32,
        UIAllPurpose_9 = 0xe1u32,
        UIAllPurpose_CornyDesaturation = 0x12au32,
        UIAllPurpose_LoadingSystemImage = 0x119u32,
        UIAllPurpose_OrangeOverlay = 0x128u32,
        UIAutoPlay_NotifyUI = 0x116u32,
        UIBaseMenuBg = 0xa4u32,
        UIBaseMenuBg_2 = 0xa5u32,
        UIBossHpGauge = 0x10fu32,
        UIBossHpGauge_Engels = 0x110u32,
        UIButtonHelp = 0xacu32,
        UICapture = 0xecu32,
        UICathoderayTube = 0xddu32,
        UICenterTelopDlc = 0x12cu32,
        UIChapterSelectLayout = 0x7du32,
        UIChipColor = 0x126u32,
        UICiws = 0x9fu32,
        UICore2BWakeupBlind = 0x41u32,
        UICore2BWakeupLayout = 0x40u32,
        UICoreMenuItemActiveSkillWindow = 0x49u32,
        UICoreMenuItemBg = 0x35u32,
        UICoreMenuItemButtonHelp = 0x38u32,
        UICoreMenuItemButtonHelpWithBase = 0x39u32,
        UICoreMenuItemDescription = 0x37u32,
        UICoreMenuItemGameOver = 0x7cu32,
        UICoreMenuItemItemWindow = 0x46u32,
        UICoreMenuItemKeyConfigDialog = 0x45u32,
        UICoreMenuItemLayout = 0x3fu32,
        UICoreMenuItemMessageWindow = 0x4cu32,
        UICoreMenuItemNovelWindow = 0x4fu32,
        UICoreMenuItemNovelWindow_2 = 0x50u32,
        UICoreMenuItemPercentage = 0x36u32,
        UICoreMenuItemPodTalkLayout = 0x53u32,
        UICoreMenuItemPodTalkNoise = 0x54u32,
        UICoreMenuItemPodWindow = 0x48u32,
        UICoreMenuItemPulldown = 0x32u32,
        UICoreMenuItemPulldownOption = 0x33u32,
        UICoreMenuItemPulldownScrollLeft = 0x51u32,
        UICoreMenuItemPulldownScrollRight = 0x52u32,
        UICoreMenuItemScrollMenu = 0x42u32,
        UICoreMenuItemScrollMenuWide = 0x43u32,
        UICoreMenuItemSelectLayout = 0x4eu32,
        UICoreMenuItemSubtitles = 0x4bu32,
        UICoreMenuItemSystemMessageWindow = 0x4du32,
        UICoreMenuItemWeaponWindow = 0x47u32,
        UICoreMenuItemYesNoDialog = 0x44u32,
        UICorpseMarker = 0xc9u32,
        UICorpseMenu = 0x3du32,
        UICredit = 0xedu32,
        UICreditFade = 0xf1u32,
        UICredit_2 = 0xeeu32,
        UICredit_3 = 0xefu32,
        UIDamage = 0x4u32,
        UIDataSelect = 0x34u32,
        UIDisableInputPopUpMes = 0x98u32,
        UIDisableInputPopUpMesJamming = 0x99u32,
        UIDlcRecordWidth = 0x12eu32,
        UIDmgAnim = 0x2cu32,
        UIDmgEnemy = 0x1bu32,
        UIDmgEnemy8 = 0x22u32,
        UIDmgEnemyMgr = 0x2au32,
        UIDmgEnemy_10 = 0x24u32,
        UIDmgEnemy_11 = 0x25u32,
        UIDmgEnemy_12 = 0x26u32,
        UIDmgEnemy_2 = 0x1cu32,
        UIDmgEnemy_3 = 0x1du32,
        UIDmgEnemy_4 = 0x1eu32,
        UIDmgEnemy_5 = 0x1fu32,
        UIDmgEnemy_6 = 0x20u32,
        UIDmgEnemy_7 = 0x21u32,
        UIDmgEnemy_9 = 0x23u32,
        UIEndRoll = 0xfcu32,
        UIEndRollNoise = 0xfbu32,
        UIEndRollRoute = 0xfeu32,
        UIEndRollRoute_2 = 0xffu32,
        UIEndRollShooting = 0xf8u32,
        UIEndRollShooting_2 = 0xf9u32,
        UIEndRollShooting_3 = 0xfau32,
        UIEndRoll_2 = 0xfdu32,
        UIEnemyHacking = 0x11u32,
        UIEnemyHpGaugeBoss = 0x91u32,
        UIEnemyHpGaugeNormal = 0x90u32,
        UIEventAreaName = 0x112u32,
        UIEventLogo = 0x11du32,
        UIEventLogo_2 = 0x11eu32,
        UIEventLogo_3 = 0x11fu32,
        UIEventSkip = 0x3au32,
        UIEventSkip_2 = 0x3bu32,
        UIEventSkip_3 = 0x3cu32,
        UIExpPoint = 0x27u32,
        UIExpPoint_2 = 0x28u32,
        UIExpPoint_3 = 0x29u32,
        UIFastTravel = 0x71u32,
        UIFishingArea_NotifyUI = 0x105u32,
        UIFishingTutorialIcon = 0x104u32,
        UIGlitchEffect = 0xe4u32,
        UIGunCursor = 0x9eu32,
        UIGunRange = 0x9du32,
        UIGunRangeCursor = 0xa0u32,
        UIHackingActiveIn = 0xcbu32,
        UIHackingBugNoise_BW_GLOW = 0x10au32,
        UIHackingCard = 0x102u32,
        UIHackingClear = 0xcau32,
        UIHackingDirection = 0x108u32,
        UIHackingMenu = 0xcfu32,
        UIHackingMenu_2 = 0xd0u32,
        UIHackingMenu_3 = 0xd1u32,
        UIHackingMenu_4 = 0xd2u32,
        UIHackingMenu_5 = 0xd3u32,
        UIHackingMenu_6 = 0xd4u32,
        UIHackingMenu_7 = 0xd5u32,
        UIHackingObjectPanel = 0xceu32,
        UIHackingPassiveIn = 0xccu32,
        UIHackingStart = 0x109u32,
        UIKeyConfigLayout = 0x2fu32,
        UILoading = 0xe7u32,
        UILogInfo = 0x7au32,
        UILogInfoParts = 0x7bu32,
        UIMapCursor = 0xb5u32,
        UIMapMultiIcon = 0xb7u32,
        UIMapPlIcon = 0xb6u32,
        UIMarker_2 = 0xc0u32,
        UIMarker_3 = 0xc1u32,
        UIMarker_Item = 0xc3u32,
        UIMarker_MainQuest = 0xc7u32,
        UIMarker_Quest = 0xc2u32,
        UIMarker_Shop = 0xc4u32,
        UIMarker_Shop2 = 0xc5u32,
        UIMarker_Shop3 = 0xc6u32,
        UIMarker_Talk = 0xc8u32,
        UIMiniMap = 0xb1u32,
        UIMiniMapMultiIcon = 0xb2u32,
        UIMiniMapSosIcon = 0xb3u32,
        UIMiniMapTargetIconInAnim = 0xb4u32,
        UIMiniMapTargetIconInAnim_2 = 0xb9u32,
        UINetworkInfo = 0xbdu32,
        UINetworkMessage = 0xbau32,
        UINetworkMessageHighlight = 0xbcu32,
        UINetworkMessage_2 = 0xbbu32,
        UINetworkWarning = 0x113u32,
        UINetworkWarning_Connecting = 0x114u32,
        UINpcIcon = 0x19u32,
        UIOperatingRatio = 0xb0u32,
        UIOptionBrightnessAdjustment = 0x2eu32,
        UIOptionMenu = 0x2du32,
        UIOptionMenuSliderGroup = 0x6fu32,
        UIPCKeyConfigItemInputWindow = 0x31u32,
        UIPCKeyConfigLayout = 0x30u32,
        UIPauseMap = 0xb8u32,
        UIPauseMenuEvent = 0xa2u32,
        UIPauseMenuHack = 0xa1u32,
        UIPauseMenuItemActiveSkillLayout = 0x59u32,
        UIPauseMenuItemDataDetailsWindow = 0x6cu32,
        UIPauseMenuItemDataModelViewTitle = 0x6du32,
        UIPauseMenuItemDataScrollMenu = 0x6bu32,
        UIPauseMenuItemEquipLayout = 0x57u32,
        UIPauseMenuItemEquipSet = 0x58u32,
        UIPauseMenuItemItemMenuLayout = 0x5fu32,
        UIPauseMenuItemPluginChipChip = 0x5cu32,
        UIPauseMenuItemPluginChipChipEx = 0x5du32,
        UIPauseMenuItemPluginChipLayout = 0x5au32,
        UIPauseMenuItemPluginChipLockSlot = 0x5bu32,
        UIPauseMenuItemPluginChipStorageCapacity = 0x5eu32,
        UIPauseMenuItemQuantity = 0x60u32,
        UIPauseMenuItemQuestDetails = 0x55u32,
        UIPauseMenuItemSetWeapon = 0x65u32,
        UIPauseMenuItemStatus = 0x56u32,
        UIPauseMenuItemWeaponCategory = 0x67u32,
        UIPauseMenuItemWeaponDetails = 0x6au32,
        UIPauseMenuItemWeaponExchange = 0x62u32,
        UIPauseMenuItemWeaponList = 0x64u32,
        UIPauseMenuItemWeaponListWindow = 0x68u32,
        UIPauseMenuItemWeaponName = 0x63u32,
        UIPauseMenuItemWeaponSet = 0x66u32,
        UIPauseMenuItemWeaponStory = 0x69u32,
        UIPauseMenuOut = 0xa3u32,
        UIPinchGlitch = 0xafu32,
        UIPlApGauge = 0x8eu32,
        UIPlCorpseLike = 0xaeu32,
        UIPlInfo = 0x9au32,
        UIPlInfo_2 = 0x9bu32,
        UIPlInfo_3 = 0x9cu32,
        UIPlLevelUp = 0xadu32,
        UIPlayRecord = 0x11cu32,
        UIPlayerHpGauge = 0x5u32,
        UIPlayerHpGaugeHacking = 0x6u32,
        UIPlayerLockCursor = 0x7u32,
        UIPlayerMultiLockCursor = 0x9u32,
        UIPlayerSuicideTimer = 0xau32,
        UIPlayerSuicideTimer_2 = 0x115u32,
        UIPodEquipIcon = 0x1au32,
        UIPodFishingIcon = 0x101u32,
        UIPodProgramDownloadGauge = 0x11au32,
        UIPodProgramExecIcon = 0x118u32,
        UIRecoveryMgr = 0x2bu32,
        UIShopMenuItemLayout = 0x73u32,
        UIShopMenuItemQuantity = 0x75u32,
        UIShopMenuItemScrollMenu = 0x74u32,
        UIShortcutMenu = 0x76u32,
        UIShortcutMenuItemEquip = 0x10du32,
        UIShortcutMenuItemMain = 0x77u32,
        UIShortcutMenuItemPod = 0x10cu32,
        UIShortcutMenuItemSub = 0x78u32,
        UIShortcutMenuPlayable = 0x79u32,
        UISpectrumAnalyzers = 0x93u32,
        UIStaffTelop = 0x120u32,
        UIStaffTelop_Left = 0x121u32,
        UIStaffTelop_Right = 0x122u32,
        UISubQuestImage = 0x100u32,
        UISubQuestTimer = 0x106u32,
        UISubQuestTimer_Emil = 0x107u32,
        UISubQuestTimer_TopRight = 0x129u32,
        UISubtitleEvent = 0xe5u32,
        UISubtitleEventPV = 0xe6u32,
        UISupportMessage = 0xbeu32,
        UISupportMessageId = 0xbfu32,
        UITVFilter = 0x12bu32,
        UITargetIconHacking = 0x18u32,
        UITerminalMenuMailBoxLayout = 0x72u32,
        UITerminalMenuTransporter = 0x70u32,
        UITimerHacking = 0x8du32,
        UITitleLicense = 0x111u32,
        UITitleMenu = 0x2u32,
        UITrialEndSlate = 0x125u32,
        UITrialStoryLine = 0x124u32,
        UITrialTitle = 0x123u32,
        UITutorial = 0x17u32,
        UITutorialMessage = 0x117u32,
        UIWideUseMenu = 0xa6u32,
        UIWideUsePulldownMenu = 0xa8u32,
        UIWideUsePulldownMenuItem = 0xa9u32,
        UIWideUsePulldownMenuItem_2 = 0xabu32,
        UIWideUsePulldownMenu_2 = 0xaau32,
        UIWideUseScrollMenu = 0xa7u32,
        UiAfterClearance_Bit = 0xf5u32,
        UiAfterClearance_dbEasyModelSet = 0xf4u32,
        UiAfterClearance_dbEasyModelSet_Warning = 0xf6u32,
        UiAfterClearance_dbFlag = 0xf3u32,
        UiAfterClearance_dbMenu = 0xf2u32,
        UiCoreMenuItemPluginChipWindow = 0x4au32,
        UiGamecenterUnderlay = 0x6eu32,
        cAutomode_NotifyUI = 0x94u32,
        cHackingToTheGate_NotifyUI = 0xcdu32,
        cItemShortcut_ShortcutPlayableUI = 0x10bu32,
        cItemShortcutItem_ShortcutPlayableUI = 0x10eu32,
        cRollIcon_MapLoadingUI = 0xebu32,
        cSaveArea_NotifyUI = 0x95u32,
        cUIDialog_DialogUI = 0x3eu32,
        cUIDialog_DialogUI_2 = 0x11bu32,
        cUITest = 0x0u32,
        cUITitleNameEntry = 0x3u32,
        uiLoadingIcon = 0xe8u32,
        uiLoadingIcon_2 = 0xe9u32,
    });
    crate :: c_enum ! (eUIMessageWindowState : u32 {
        MSGWIN_CLOSED = 0x0u32,
        MSGWIN_CLOSING = 0x7u32,
        MSGWIN_FINISHED = 0x5u32,
        MSGWIN_OPENING = 0x1u32,
        MSGWIN_PAGE_FULL = 0x3u32,
        MSGWIN_TYPING = 0x2u32,
        MSGWIN_WAIT_INPUT = 0x4u32,
    });
    crate :: c_enum ! (sLogCtrlType : u32 {
        DestroyedX = 0xbu32,
        EffectItem = 0x4u32,
        GotMail = 0xau32,
        ItemCapacityFull = 0x8u32,
        ItemObtained = 0x0u32,
        ItemUsed = 0x1u32,
        ItemUsedXRemaining = 0x2u32,
        QuestNotificationMaybe = 0x9u32,
        RingsX = 0xcu32,
        UNKN6CrcBased = 0x6u32,
        UNKN7 = 0x7u32,
        WSTRPlayerNamesDataLost = 0x5u32,
        XGoldObtained = 0x3u32,
    });
}
pub mod hap {
    pub mod Actions {
        crate :: c_enum ! (FadeColor : u32 {
            BLACK = 0xff000000u32,
            WHITE = 0xffffffffu32,
        });
        crate :: c_enum ! (ArchiveDispKind : u32 {
            ARCHIVE_IMAGE = 0x0u32,
            HACKING_CARD = 0x3u32,
            HACKING_DIRECTION = 0x2u32,
            SUBQUEST_IMAGE = 0x1u32,
        });
    }
    pub mod Generator {
        crate :: c_enum ! (EnemyResourceStatus : u32 {
            ALIVE = 0x1u32,
            INACTIVE = 0x0u32,
            OFF = 0x4u32,
            READY_TO_SPAWN = 0x2u32,
            SPAWNED_AND_MONITORING = 0x3u32,
        });
    }
    pub mod mruby {
        pub mod value_h {
            pub mod defines {
                crate :: c_enum ! (define_MRB_INT_BIT : u8 {
                    MRB_INT_BIT = 0x20u8,
                });
            }
            crate :: c_enum ! (mrb_vtype : u32 {
                MRB_TT_ARRAY = 0xeu32,
                MRB_TT_CLASS = 0x9u32,
                MRB_TT_CPTR = 0x7u32,
                MRB_TT_DATA = 0x15u32,
                MRB_TT_ENV = 0x14u32,
                MRB_TT_EXCEPTION = 0x12u32,
                MRB_TT_FALSE = 0x0u32,
                MRB_TT_FIBER = 0x16u32,
                MRB_TT_FILE = 0x13u32,
                MRB_TT_FIXNUM = 0x3u32,
                MRB_TT_FLOAT = 0x6u32,
                MRB_TT_FREE = 0x1u32,
                MRB_TT_HASH = 0xfu32,
                MRB_TT_ICLASS = 0xbu32,
                MRB_TT_MAXDEFINE = 0x17u32,
                MRB_TT_MODULE = 0xau32,
                MRB_TT_OBJECT = 0x8u32,
                MRB_TT_PROC = 0xdu32,
                MRB_TT_RANGE = 0x11u32,
                MRB_TT_SCLASS = 0xcu32,
                MRB_TT_STRING = 0x10u32,
                MRB_TT_SYMBOL = 0x4u32,
                MRB_TT_TRUE = 0x2u32,
                MRB_TT_UNDEF = 0x5u32,
            });
        }
        pub mod version_h {
            pub mod defines {
                crate :: c_enum ! (define_MRUBY_BIRTH_YEAR : u16 {
                    MRUBY_BIRTH_YEAR = 0x7dau16,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_DAY : u8 {
                    MRUBY_RELEASE_DAY = 0x13u8,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_MAJOR : u8 {
                    MRUBY_RELEASE_MAJOR = 0x1u8,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_MINOR : u8 {
                    MRUBY_RELEASE_MINOR = 0x1u8,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_MONTH : u8 {
                    MRUBY_RELEASE_MONTH = 0xbu8,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_NO : u16 {
                    MRUBY_RELEASE_NO = 0x2775u16,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_TEENY : u8 {
                    MRUBY_RELEASE_TEENY = 0x1u8,
                });
                crate :: c_enum ! (define_MRUBY_RELEASE_YEAR : u16 {
                    MRUBY_RELEASE_YEAR = 0x7deu16,
                });
            }
        }
    }
    pub mod hap_action {
        crate :: c_enum ! (HapConditional : u32 {
            AND = 0x0u32,
            NAND = 0x2u32,
            OR = 0x1u32,
        });
        crate :: c_enum ! (HapConditionalMode : u32 {
            AND = 0x0u32,
            NAND = 0x2u32,
            OR = 0x1u32,
            REPEATING = 0x3u32,
        });
    }
    pub mod GridCategories {
        crate :: c_enum ! (MeshToggleIndex : u32 {
            Area1_33 = 0x21u32,
            Area2_32 = 0x20u32,
            Area2_D_57 = 0x39u32,
            Area3_31 = 0x1fu32,
            Church_25 = 0x19u32,
            Church_floor_AFTER_27 = 0x1bu32,
            Church_floor_BEFORE_26 = 0x1au32,
            DLCwall_after_61 = 0x3du32,
            DLCwall_before_60 = 0x3cu32,
            Distance_24 = 0x18u32,
            ElevatorArea_39 = 0x27u32,
            Inbuild_after_6 = 0x6u32,
            Inbuild_before_5 = 0x5u32,
            Library_34 = 0x22u32,
            Library_Ceiling_AFTER_37 = 0x25u32,
            Library_Ceiling_BEFORE_38 = 0x26u32,
            RedgirlRoom_29 = 0x1du32,
            Sideview_L_35 = 0x23u32,
            Sideview_R_36 = 0x24u32,
            Sideview_Room_56 = 0x38u32,
            Sideview_blind_55 = 0x37u32,
            Under_Church_28 = 0x1cu32,
            audience_51 = 0x33u32,
            audience_high_50 = 0x32u32,
            audience_low_52 = 0x34u32,
            audience_middle_49 = 0x31u32,
            audience_sea_high_54 = 0x36u32,
            audience_sea_middle_53 = 0x35u32,
            broken_floor_44 = 0x2cu32,
            build_break_40 = 0x28u32,
            camp_after_23 = 0x17u32,
            camp_before_22 = 0x16u32,
            deadarm_0 = 0x0u32,
            door_after_15 = 0xfu32,
            door_before_14 = 0xeu32,
            dummyshadow_59 = 0x3bu32,
            fall_floor_43 = 0x2bu32,
            g10822break_01_1 = 0x1u32,
            g10822break_02_2 = 0x2u32,
            g10822break_03_3 = 0x3u32,
            g11716_48 = 0x30u32,
            hangerfloor_4 = 0x4u32,
            heads01_41 = 0x29u32,
            heads02_42 = 0x2au32,
            nolowmap_RV_ashiba_after_17 = 0x11u32,
            nolowmap_RV_ashiba_before_16 = 0x10u32,
            nolowmap_RV_house_after_19 = 0x13u32,
            nolowmap_RV_house_before_18 = 0x12u32,
            nolowmap_adammayu_7 = 0x7u32,
            nolowmap_hari_9 = 0x9u32,
            nolowmap_hourakugareki_8 = 0x8u32,
            nolowmap_hourakugo_11 = 0xbu32,
            nolowmap_hourakumae_10 = 0xau32,
            nolowmap_theater_45 = 0x2du32,
            nolowmap_theater_Entrance_46 = 0x2eu32,
            shelterobject_13 = 0xdu32,
            shutter_20 = 0x14u32,
            theater_12 = 0xcu32,
            theater_OS12OutsideWall00_47 = 0x2fu32,
            theater_ceiling_TOPVIEW_21 = 0x15u32,
            yorhaBattle_30 = 0x1eu32,
            yorhaBattle_D_58 = 0x3au32,
        });
    }
    pub mod novel {
        crate :: c_enum ! (PlayState : u32 {
            ERROR = 0x4u32,
            FINISHED = 0x3u32,
            IDLE = 0x0u32,
            PLAYING = 0x2u32,
            START = 0x1u32,
        });
        crate :: c_enum ! (TokenKind : u32 {
            EXIT = 0x8u32,
            GO = 0x3u32,
            IF = 0xcu32,
            LABEL = 0x2u32,
            MARKUP = 0xeu32,
            PAGE = 0x5u32,
            PAGE_END = 0x6u32,
            SELE = 0x4u32,
            SIG = 0x9u32,
            STATEOFF = 0xbu32,
            STATEON = 0xau32,
            TEXT = 0x7u32,
            THEN = 0xdu32,
        });
    }
    crate :: c_enum ! (AreaResetType : u32 {
        INSIDE = 0x2u32,
        NONE = 0x0u32,
        OUTSIDE = 0x1u32,
        OUTSIDE_PREVIOUS = 0x3u32,
    });
    crate :: c_enum ! (CONDITION_STATE_TYPE : u32 {
        ActionNodeState = 0x0u32,
        EntityLayoutState = 0x4u32,
        Parameter_Method = 0x2u32,
        SignalEvent = 0x3u32,
        SignalState = 0x1u32,
    });
    crate :: c_enum ! (ComparisonOperator : u32 {
        EQUAL_ALL_FIELDS = 0x0u32,
        EQUAL_CRC_ONLY = 0x6u32,
        GREATER_OR_EQUAL = 0x5u32,
        GREATER_THAN = 0x4u32,
        LESS_OR_EQUAL = 0x3u32,
        LESS_THAN = 0x2u32,
        NOT_EQUAL_ANY_FIELD = 0x1u32,
        NOT_EQUAL_CRC_ONLY = 0x7u32,
    });
    crate :: c_enum ! (CoreLanguage : u32 {
        CN = 0xau32,
        DE = 0x3u32,
        EL = 0x9u32,
        ES = 0x5u32,
        FC = 0x8u32,
        FR = 0x4u32,
        GB = 0x2u32,
        INVALID = 0xffffffffu32,
        IT = 0x6u32,
        JAPANESE = 0x0u32,
        KR = 0xcu32,
        PT = 0x7u32,
        TW = 0xbu32,
        US = 0x1u32,
    });
    crate :: c_enum ! (CriFsLoaderStatus : u32 { });
    crate :: c_enum ! (CriSlotType : u32 {
        CRIWARE_BINDED = 0x2u32,
        EMPTY_SLOT = 0x0u32,
        ROOT_DIRECTORY = 0x1u32,
    });
    crate :: c_enum ! (EffectResourceState : u32 {
        STATE_AWAIT_FILES = 0x2u32,
        STATE_INITIAL = 0x0u32,
        STATE_LOAD_FAILED = 0x7u32,
        STATE_LOAD_FROM_DISK = 0x1u32,
        STATE_PARSE_HEADER = 0x3u32,
        STATE_READY = 0x4u32,
        STATE_RELEASE = 0x6u32,
        STATE_RELEASE_COUNTDOWN = 0x5u32,
    });
    crate :: c_enum ! (EnemyAreasFlags : u16 {
        ESCAPE_AREA_EXISTS = 0x80u16,
        GUARD_AREA_EXISTS = 0x40u16,
        PLAYER_IN_ESCAPE_AREA = 0x8u16,
        PLAYER_IN_LONG_GUARD_RANGE = 0x4u16,
        PLAYER_IN_SEARCH_AREA = 0x21u16,
        PLAYER_IN_SHORT_GUARD_RANGE = 0x2u16,
        SEARCH_AREA_EXISTS = 0x20u16,
    });
    crate :: c_enum ! (FileLoadError : u32 {
        LOAD_ERR = 0x2u32,
        LOAD_ERR_NONE = 0xffffffffu32,
        LOAD_ERR_WTA_WTP_PAIR_FAIL = 0x0u32,
        UNKNOWN_0x1 = 0x1u32,
        UNKNOWN_0x3 = 0x3u32,
        UNKNOWN_0x4 = 0x4u32,
        UNKNOWN_0x8 = 0x8u32,
    });
    crate :: c_enum ! (FlightMode : u32 {
        FLIGHTMODE_OFF = 0x1u32,
        FLIGHTMODE_ON = 0x0u32,
    });
    crate :: c_enum ! (GravityZoneState : u32 {
        STATE_BOX_FIXED_A = 0x4u32,
        STATE_BOX_FIXED_B = 0x5u32,
        STATE_CYLINDER_PULL = 0x6u32,
        STATE_CYLINDER_PUSH = 0x7u32,
        STATE_HOLLOW_BOX = 0x8u32,
        STATE_SPHERE_FIXED_A = 0x2u32,
        STATE_SPHERE_FIXED_B = 0x3u32,
        STATE_SPHERE_PULL = 0x0u32,
        STATE_SPHERE_PUSH = 0x1u32,
    });
    crate :: c_enum ! (GridFileState : u32 {
        BEGIN_LOAD = 0x1u32,
        BEGIN_UNLOAD = 0x6u32,
        BROADCAST_ROOM_MSG = 0x4u32,
        INITIAL_STATE = 0x0u32,
        LOADED_WAITING = 0x5u32,
        WAIT_FOR_FILE_FREE = 0x7u32,
        WAIT_FOR_FILE_IO = 0x2u32,
        WAIT_FOR_ROOM_BUILD = 0x3u32,
    });
    crate :: c_enum ! (GridState : u32 {
        CREATE_INSTANCE = 0x2u32,
        INSTANCE_RELEASE = 0x4u32,
        STABLE = 0x3u32,
        STANDBY = 0x0u32,
        START_DATA_RELEASE = 0x5u32,
        WAIT_DATA_RELEASED = 0x6u32,
        WAIT_READ_DATA = 0x1u32,
    });
    crate :: c_enum ! (HackingState : u32 {
        DELAYED_START = 0x1u32,
        ENTERING = 0x2u32,
        EXITING = 0x6u32,
        EXIT_FADE = 0x7u32,
        IDLE = 0x0u32,
        POST_ENTER = 0x3u32,
        RELOAD_PHASE = 0x9u32,
        RESULT_WAIT = 0x5u32,
        SIMPLE_EXIT = 0x8u32,
        STORY_TRANSITION = 0x4u32,
        STORY_TRIGGER = 0xau32,
    });
    crate :: c_enum ! (HapActionAttributes : u32 {
        Conditional = 0x8u32,
        ConditionalAction = 0x18u32,
        Conditional_408 = 0x408u32,
        Conditional_c08 = 0xc08u32,
        DISABLED = 0x1u32,
        DISABLED_ON_RESET = 0x2u32,
        DONE = 0x800000u32,
        Disabled_12 = 0x12u32,
        Disabled_13 = 0x13u32,
        EnabledAction = 0x10u32,
        Enabled_1000 = 0x1000u32,
        INACTIVE = 0x100000u32,
        ON_DISABLE_CALLED = 0x400000u32,
        ON_EXECUTE_CALLED = 0x200000u32,
        RUNTIME_DISABLED = 0x4u32,
    });
    crate :: c_enum ! (HapAttributes : u32 {
        ATTR_MARKED_FOR_DELETION = 0x800u32,
        ATTR_PENDING_DEACTIVATE = 0x1000u32,
        ATTR_SKIP_FORCE_CHECK = 0x8u32,
        ATTR_SUSPENDED = 0x4000u32,
        DISABLED = 0x1u32,
        DISABLED_ON_RESET = 0x2u32,
        FORCE_SUSPEND = 0x2000u32,
        RESET_ON_DEACTIVATE = 0x4u32,
        RUNTIME_DISABLED = 0x400u32,
    });
    crate :: c_enum ! (HapDocumentSectionCrc : u32 {
        CRC_ACTION = 0x406089a4u32,
        CRC_BEHAVIOR = 0xc2ddc2e6u32,
        CRC_CH = 0x4c60c3f1u32,
        CRC_DISABLED = 0x84fe6ee3u32,
        CRC_DONE = 0x102de0abu32,
        CRC_FLAGS = 0xcac46ebeu32,
        CRC_LAYOUT = 0x3a3a6be2u32,
        CRC_LAYOUT_ENABLE = 0x8898dff4u32,
        CRC_QUEST = 0x82d6d713u32,
        CRC_SCENE = 0x18b8c0deu32,
        CRC_SCENE_STATE = 0x6b8ce530u32,
        CRC_SIZE = 0xf7c0246au32,
        CRC_USER0 = 0xfb56b5c3u32,
        CRC_USER1 = 0x8c518555u32,
        CRC_USER2 = 0x1558d4efu32,
        CRC_USER3 = 0x625fe479u32,
        CRC_VALUE = 0x1d775834u32,
        CRC_VALUES = 0x3d0b49d0u32,
        CRC_VERSION = 0xbf1cd3c3u32,
    });
    crate :: c_enum ! (HapGroupFlags : u32 {
        LOADING_POINT = 0x40u32,
        LOADING_POINT_LOADED = 0x8000u32,
        MARKED_FOR_REMOVAL = 0x1000u32,
        OFF = 0x1u32,
        OFF_BY_SCRIPT = 0x400u32,
        OFF_BY_TOKENS = 0x800u32,
        PAUSED_BY_TOKENS = 0x4000u32,
        STARTS_OFF = 0x2u32,
        STOPPED = 0x2000u32,
        TOKENS_OFF_WHEN_PRESENT = 0x10u32,
        TOKENS_PAUSE_WHEN_ABSENT = 0x30u32,
        TOKENS_PAUSE_WHEN_PRESENT = 0x20u32,
    });
    #[allow(non_upper_case_globals)]
    impl HapGroupFlags {
        #[deprecated(note = "renamed to LOADING_POINT")]
        pub const NEEDS_UPDATE: Self = Self::LOADING_POINT;
        #[deprecated(note = "renamed to LOADING_POINT_LOADED")]
        pub const IS_PARSED: Self = Self::LOADING_POINT_LOADED;
        #[deprecated(note = "renamed to MARKED_FOR_REMOVAL")]
        pub const IS_MARKED: Self = Self::MARKED_FOR_REMOVAL;
        #[deprecated(note = "renamed to OFF")]
        pub const ACTIVE: Self = Self::OFF;
        #[deprecated(note = "renamed to OFF_BY_SCRIPT")]
        pub const DISABLED: Self = Self::OFF_BY_SCRIPT;
    }
    crate :: c_enum ! (HapReactionState : u32 {
        DONE = 0x0u32,
        New_Name__1 = 0x2u32,
        New_Name__2 = 0x3u32,
        WAIT = 0x1u32,
    });
    crate :: c_enum ! (HapZLoaderStage : u32 {
        COUNT = 0x6u32,
        DOC = 0x5u32,
        DOC_BEGIN = 0x4u32,
        DONE = 0x8u32,
        FAILED = 0x9u32,
        GROUP = 0x3u32,
        GROUP_BEGIN = 0x2u32,
        HAPS = 0x7u32,
        ROOT = 0x0u32,
        VERSION = 0x1u32,
    });
    crate :: c_enum ! (InterpretedLoaderStatus : u32 {
        Error = 0x0u32,
        Finished = 0x3u32,
        InProgress = 0x1u32,
        Success = 0x2u32,
    });
    crate :: c_enum ! (LayoutState : u32 {
        Created = 0x5u32,
        Dead = 0x7u32,
        Empty = 0x0u32,
        Err = 0x9u32,
        Loaded = 0x2u32,
        Loading = 0x1u32,
        OnHold = 0x4u32,
        Stay = 0x3u32,
        Terminated = 0x8u32,
    });
    crate :: c_enum ! (MapGridLoadState : u32 {
        GRID_STATE_PENDING_FIRST_UPDATE = 0x1u32,
        GRID_STATE_RUNNING = 0x0u32,
        GRID_STATE_WAITING_FOR_FINISH = 0x2u32,
    });
    crate :: c_enum ! (MapResolutionType : u32 {
        HIGH = 0x1u32,
        LOW = 0x2u32,
        None = 0x0u32,
    });
    crate :: c_enum ! (PhaseDataState : u32 {
        LOADING = 0x1u32,
        STATE_0 = 0x0u32,
        STATE_2 = 0x2u32,
        STATE_3 = 0x3u32,
    });
    crate :: c_enum ! (PhaseLoadingState : u32 {
        EMIT_SIGNAL = 0x4u32,
        INIT = 0x0u32,
        LOAD_MAP_ROOMS = 0x1u32,
        SETUP_PLAYER = 0x2u32,
        UNKN_5 = 0x5u32,
        WAIT_FOR_CHUNKS = 0x3u32,
    });
    crate :: c_enum ! (PromptType : u32 {
        WINTYPE_CENTER = 0x3u32,
        WINTYPE_COMU = 0x6u32,
        WINTYPE_NOVEL = 0x4u32,
        WINTYPE_PLAYABLE = 0x1u32,
        WINTYPE_PLAYABLE_HACKING = 0x2u32,
        WINTYPE_PODTALK = 0x5u32,
        WINTYPE_SIMPLE_TALK = 0x7u32,
        WINTYPE_TALK = 0x0u32,
    });
    crate :: c_enum ! (PuidConditionType : u32 {
        ENTITY_LAYOUT_STATE = 0x4u32,
        EVENT_STATE = 0x1u32,
        FUNCTION_CALL = 0x2u32,
        HAP_STATE = 0x0u32,
        POST_SIGNAL_IF_NOT_EXISTS = 0x3u32,
    });
    crate :: c_enum ! (RB_Color : u32 {
        BLACK = 0x0u32,
        RED = 0x1u32,
    });
    crate :: c_enum ! (ReadStage : u32 {
        END = 0x0u32,
        READ_DOCUMENT_BIN = 0x2u32,
        READ_DOCUMENT_Z = 0x5u32,
        READ_GROUP_BIN = 0x1u32,
        READ_GROUP_Z = 0x4u32,
        READ_HAP_BIN = 0x3u32,
        READ_HAP_Z = 0x6u32,
    });
    #[allow(non_upper_case_globals)]
    impl ReadStage {
        #[deprecated(note = "renamed to END")]
        pub const CLEAN: Self = Self::END;
    }
    crate :: c_enum ! (ScrollMapInterType : u32 {
        ESS = 0x4u32,
        MINUS = 0x3u32,
        NORM = 0x1u32,
        PLUS = 0x2u32,
    });
    crate :: c_enum ! (ShootingType : u32 {
        Laser = 0x7u32,
        Mass = 0x5u32,
        MassExplosion = 0x6u32,
        None = 0x0u32,
        OneWay = 0x1u32,
        Scatter = 0x4u32,
        SixWay = 0x3u32,
        ThreeWay = 0x2u32,
    });
    crate :: c_enum ! (Spaceship : u32 {
        EQUAL = 0x0u32,
        GREATER = 0x1u32,
        LESS = 0xffffffffu32,
    });
    crate :: c_enum ! (SpawnParamFlag1c : u32 {
        IS_MAP_MAYBE = 0x40000000u32,
    });
    crate :: c_enum ! (StatePredicate : u32 {
        EQUAL = 0x0u32,
        GREATER_OR_EQUAL = 0x5u32,
        GREATER_THAN = 0x4u32,
        HAS_STATE = 0x6u32,
        LESS_OR_EQUAL = 0x3u32,
        LESS_THAN = 0x2u32,
        NOT_EQUAL = 0x1u32,
        NOT_HAS_STATE = 0x7u32,
    });
    crate :: c_enum ! (TokenFlag : u32 {
        UNKN_1 = 0x4000u32,
        UNKN_2 = 0x800u32,
    });
    crate :: c_enum ! (TravelPointMapVisibility : u32 {
        ALWAYS_VISIBLE = 0x1u32,
        BY_PHASE_TABLE = 0x0u32,
        NEVER_VISIBLE = 0x2u32,
    });
    crate :: c_enum ! (TreeState : u8 {
        HAS_DATA = 0x0u8,
        IS_EMPTY = 0x1u8,
    });
    crate :: c_enum ! (crc : u32 {
        _quot_CLR_quot_ = 0x5434da5au32,
        _quot_DONE_quot__crc = 0x26b80d1fu32,
        _quot_EM_quot_ = 0xc4ba9492u32,
        _quot_OFF_quot_ = 0xbd1b1fc9u32,
        _quot_PL_quot_ = 0x84084210u32,
        _quot_R_OPENING_quot_ = 0x9ab76993u32,
        _quot_RobotMt_Boss_A_quot_ = 0x71e8f598u32,
        _quot_RobotMt_Prologue_A_quot_ = 0xdfaf6354u32,
        _0_crc = 0xf4dbdf21u32,
        _1_crc = 0x83dcefb7u32,
        BREAK = 0xfb28926au32,
        CAM = 0x6c92a9e2u32,
        ON_LOADED = 0x415b0fbu32,
        ON_MOUNTED = 0xd18d76b4u32,
        ON_MOUNTING = 0x592d0b3u32,
        ON_TERMINATED = 0xca8ef519u32,
        SUSPENDED = 0xce578c80u32,
        crc__quot_own_podB_quot_ = 0x7c6c1775u32,
        crc__quot_own_podC_quot_ = 0xb6b27e3u32,
        false_crc = 0x2bcd6830u32,
        true_crc = 0xfdfc4c8du32,
    });
    crate :: c_enum ! (ActionUpdateResult : u32 {
        LOCK = 0x2u32,
        NONE = 0x0u32,
        RESET = 0x4u32,
        SKIP = 0x3u32,
        WAIT = 0x1u32,
    });
    crate :: c_enum ! (PhaseEventConnectType : u32 {
        CONNECT_CAPTION_WAIT = 0x3u32,
        CONNECT_EVENT = 0x1u32,
        CONNECT_NONE = 0x0u32,
        CONNECT_WALK = 0x2u32,
    });
    crate :: c_enum ! (PhaseEventStartType : u32 {
        START_AUTO_LOAD = 0x1u32,
        START_AUTO_PLAY = 0x2u32,
        START_MANUAL = 0x0u32,
        START_QUEUE_CHAIN = 0x3u32,
        START_QUEUE_NOISE = 0x4u32,
    });
    crate :: c_enum ! (PhaseEventType : u32 {
        PHASE_EVENT_NORMAL = 0x0u32,
        PHASE_EVENT_PHASE = 0x1u32,
        PHASE_EVENT_ROOM = 0x2u32,
    });
    crate :: c_enum ! (hap_action_state : u32 {
        A2_POD_END = 0x94ef158cu32,
        ACCESS_BAN_BA1600 = 0x12073c44u32,
        ACCESS_BAN_BA1610 = 0xb1c0d05u32,
        ACCESS_BAN_BA2016 = 0xf4477b6cu32,
        ACTIVATE = 0x705598e1u32,
        ACTIVE = 0xbbe63b84u32,
        AREA_WAIT = 0x3aa89d11u32,
        BATTLE = 0xe361d0b2u32,
        CANCEL = 0xa6ee02f4u32,
        CLEAR_MEMO = 0x6a3ec5e6u32,
        CREATED = 0x8d7849a2u32,
        CREATING = 0xf11a90ddu32,
        DEACTIVATE = 0xf5a9ce6cu32,
        DEACTIVATED = 0xe742eeb9u32,
        DEAD = 0xdbb0a490u32,
        DELAY = 0x45ce422bu32,
        DISABLE = 0x7000b34bu32,
        DONE = 0x26b80d1fu32,
        ELEVATOR_START = 0x42bb91b7u32,
        ELSE = 0x632eb83fu32,
        ELSE_SENDING = 0x273568eu32,
        EMPTY = 0x9f93ff74u32,
        EM_LIST_UNLOCK = 0x7ae2bcaau32,
        ENABLE = 0x3580fb4u32,
        ERR = 0x84f89937u32,
        EVENT_KILL = 0xd2bc28f9u32,
        EVENT_SKIP = 0x2de32bedu32,
        FADEIN = 0xdfa821b1u32,
        FADEIN_INIT = 0x4926452cu32,
        FADEOUT = 0xaf06e673u32,
        FADEOUT_INIT = 0xcdb021b4u32,
        FAILURE = 0x1edefddbu32,
        GETDOWN = 0x85e8c4ceu32,
        GET_POD_B = 0x3ec302f4u32,
        GET_POD_C = 0x49c43262u32,
        GIANT_ROBO_CHANGE = 0xa28a480bu32,
        HACK_FAIL = 0x5dbda372u32,
        HIT = 0xcc7564cbu32,
        HITOUT = 0x93497d6eu32,
        ICON_INVISIBLE = 0x267ae700u32,
        ICON_VISIBLE = 0xb4cb980fu32,
        IGNORE_DONE = 0xa696bd3u32,
        IGNORE_REQ = 0x9e3be50u32,
        INACTIVE = 0x4de092acu32,
        INNOISE = 0xb572274cu32,
        INSIDE = 0x4a063532u32,
        JUMP = 0x9126eba2u32,
        JUMPING = 0xb333ffa0u32,
        LIBRARY_ACCESS = 0x891ef07eu32,
        LOAD = 0x139309a9u32,
        LOADED = 0xbb7f80a1u32,
        LOADING = 0x6825c6aeu32,
        LOCK = 0xb11a76bau32,
        LOOP = 0x97caf05au32,
        LOOP_READ = 0xa51a124eu32,
        MEMORY_SAVE = 0xb697ec3cu32,
        NEAR_EMILE = 0x8705cd62u32,
        New_Name = 0x273568fu32,
        ON_BOOK_ACCESS_FAILURE = 0x5a179a54u32,
        ON_CHECK = 0x718b2290u32,
        ON_CMD_9S_CLOSE = 0xdaf35690u32,
        ON_DIE = 0x6bff8489u32,
        ON_DISABLE = 0xfb016191u32,
        ON_EM2100_COVER_DAMAGE = 0x41cde1fcu32,
        ON_EM7000_DIE = 0xb1135c02u32,
        ON_EMILE_EVENT = 0xee79e613u32,
        ON_EMILE_EVENT_BOMB = 0xa4369ab3u32,
        ON_EMILE_EVENT_ESCAPE = 0x786a5af2u32,
        ON_EM_ALIVE = 0x9b9be89du32,
        ON_ENABLE = 0xbc323feeu32,
        ON_END_CONTROL_EM = 0xeb1b2287u32,
        ON_EVENT_READY = 0x47b47017u32,
        ON_EVENT_SKIP = 0x69f40c8bu32,
        ON_EVE_HACKING_COMPLETE = 0xac7e9099u32,
        ON_EXECUTE = 0x4b273c1eu32,
        ON_FAIL = 0x31c8f009u32,
        ON_FLIGHT_UNIT_GETON = 0xbb245b10u32,
        ON_FLIGHT_UNIT_START_GETON = 0x3979e6e4u32,
        ON_FLIGHT_UNIT_START_GETON_2 = 0xc7564a38u32,
        ON_GET_ITEM = 0x13527116u32,
        ON_GROUND = 0xe86d74b4u32,
        ON_HACKING = 0xfc21221u32,
        ON_HACKING_CLEAR = 0x9915acebu32,
        ON_HACKING_FAILD = 0xebffc93eu32,
        ON_HACKING_FAILD_MT_HL = 0x29fb6b70u32,
        ON_HACKING_FAILD_MT_UHL = 0x8dd69d46u32,
        ON_HACKING_FAILD_ST_HL = 0xf62b4293u32,
        ON_HACKING_FAILED = 0x7b22b927u32,
        ON_HACKING_RATE_60_OVER = 0x1e56566bu32,
        ON_HOLD = 0xa825d647u32,
        ON_INITIALIZE = 0x9785d4dbu32,
        ON_LOAD = 0x92e93f5du32,
        ON_MT_HACKING = 0x76ce2d95u32,
        ON_NET_DIALOG_END = 0x15280cffu32,
        ON_OBJ_HACKING_CLEAR = 0x90caafb1u32,
        ON_PULLOUT = 0xf536d99bu32,
        ON_RESET = 0x1d9831ceu32,
        ON_ROBO_DOWN = 0xc5ed9e13u32,
        ON_SAVE = 0xe289e19eu32,
        ON_SHARE_BELOW = 0xe3b5ddcbu32,
        ON_SHARE_COMPLETE = 0x853862ddu32,
        ON_SHUTDOWN = 0x351c7896u32,
        ON_STARTUP = 0x50ca7c36u32,
        ON_SUCCESS = 0xdb44f372u32,
        ON_SUICIDE_BOBM = 0xc97d1088u32,
        ON_TALK = 0x28cb0efbu32,
        ON_UNIT_GETON = 0x3949e1aeu32,
        ON_UPDATED = 0x72dfba37u32,
        OUTSIDE = 0x8aaf03bcu32,
        PAUSE = 0x20ce505du32,
        PAUSED = 0xb649891du32,
        PLAY = 0x681c330eu32,
        PLAYING = 0xecbccdf8u32,
        PULLOUT = 0x7e370b41u32,
        QUEST_OFF = 0x1e682c9au32,
        QUEST_ON = 0x686f0ac0u32,
        READY = 0xdfc1471fu32,
        REQUESTED = 0xdc900540u32,
        RESTART = 0xd8bcdc1du32,
        RESUME = 0x90391726u32,
        RUN = 0xc6d1e64au32,
        R_CANT_HACKING = 0x537bee1au32,
        R_CAN_HACKING = 0x956634cfu32,
        R_CLOSED = 0xe241994du32,
        R_CLOSING = 0xc1c056e4u32,
        R_HACKED = 0x28f5e04fu32,
        R_OFF_HACKED = 0x37cc0d49u32,
        R_OPENED = 0x4bd0f3f2u32,
        R_OPENING = 0x9ab76993u32,
        SCROLLING = 0xf548be0eu32,
        SCROLLING_READ = 0xa6389280u32,
        SENDING = 0xda789e3eu32,
        SKIP = 0xcee3b8c9u32,
        STANDBY = 0xa17dd989u32,
        STARTUP = 0xdbcbaeecu32,
        STAY = 0x689c6e28u32,
        STOP = 0x8fc3fb02u32,
        SUBPHASE_START = 0xe05bc343u32,
        SUSPENDED = 0xce578c80u32,
        TB_HACKING_SUCCEED = 0xe6c770a3u32,
        TERMINATED = 0x8e99d27fu32,
        TEST_1 = 0x683e5bfau32,
        THEN = 0x7c84c46u32,
        THISFUN = 0x719345bu32,
        UPDATE = 0x68ddf2feu32,
        WAIT = 0x4b7b6e51u32,
        WAIT_DONE = 0xee3e0a30u32,
        WAIT_PLAY = 0xa09a3421u32,
        WAIT_RESPAWN = 0xaf40f7b2u32,
    });
    crate :: c_enum ! (hap_hacking_signal : u32 {
        p200_200_vsEve1 = 0xa7ada499u32,
        p200_200_vsEve1_end = 0xb58536u32,
        p200_200_vsEve2 = 0x3ea4f523u32,
        p200_200_vsEve2_end = 0x4715ffe6u32,
        p200_200_vsEve3 = 0x49a3c5b5u32,
        p200_200_vsEve3_end = 0x7a75d656u32,
    });
}
pub mod lib {
    pub mod Game {
        crate :: c_enum ! (DBDISP_FLAG : u32 {
            DBDISP_1BM_OFF = 0x22u32,
            DBDISP_AMBIENT_OFF = 0x47u32,
            DBDISP_ANIMATIONNAME_DISP = 0x2du32,
            DBDISP_ATDM_HIT_DISP = 0x10u32,
            DBDISP_BAOBJ_NO_DISP = 0xdu32,
            DBDISP_BEHAVIOR_INFO = 0x19u32,
            DBDISP_BEHAVIOR_SCR_HIT_DISP = 0x1fu32,
            DBDISP_BGOBJ_NO_DISP = 0xcu32,
            DBDISP_BHOBJ_NO_DISP = 0xeu32,
            DBDISP_BLEND_CHECK = 0x2cu32,
            DBDISP_BOUNDING_VOULME = 0x24u32,
            DBDISP_CAMERA = 0x1du32,
            DBDISP_CAMERA_MARKER_OFF = 0x6fu32,
            DBDISP_CAM_ALPHA_VOLUME = 0x20u32,
            DBDISP_CELESTIAL_OFF = 0x81u32,
            DBDISP_CHARAPROXY = 0x1eu32,
            DBDISP_CLOTH = 0x3au32,
            DBDISP_CUBEMAP_ATDISP = 0x15u32,
            DBDISP_DBPRIM_NO_DISP = 0x9u32,
            DBDISP_DIST_DISP = 0x25u32,
            DBDISP_DOF_OFF = 0x42u32,
            DBDISP_DRAW_MAP_HEX = 0xc4u32,
            DBDISP_DRAW_TEST = 0x17u32,
            DBDISP_EFFECT_EXTERNALFACTOR_DEBUG = 0x6du32,
            DBDISP_EFFECT_SCRSET_AREA = 0x5du32,
            DBDISP_EFFECT_SHADERBUFFER_DDEBUG = 0x6eu32,
            DBDISP_EM_BEZIERCURVE = 0x36u32,
            DBDISP_EM_CAM_DIS = 0x30u32,
            DBDISP_EM_NO_DISP = 0x2u32,
            DBDISP_ESPSST_ATDISP = 0x5cu32,
            DBDISP_ESP_2D_OFF = 0x62u32,
            DBDISP_ESP_AUTOALPHA_MAX1 = 0x57u32,
            DBDISP_ESP_AUTOALPHA_MAX2 = 0x58u32,
            DBDISP_ESP_AUTOSHADER_OFF = 0x69u32,
            DBDISP_ESP_BLUR_OFF = 0x65u32,
            DBDISP_ESP_CAPTURE_NO_DISP = 0x6bu32,
            DBDISP_ESP_CULL_SPHERE = 0x66u32,
            DBDISP_ESP_CUSTOMSHADER_OFF = 0x6au32,
            DBDISP_ESP_DEBUG = 0x51u32,
            DBDISP_ESP_DEBUG_ROOM_ONLY = 0x5bu32,
            DBDISP_ESP_EVENT_ONLY = 0x5fu32,
            DBDISP_ESP_EXPOSURE_OFF = 0x6cu32,
            DBDISP_ESP_GPUPARTICLE_OFF = 0x5eu32,
            DBDISP_ESP_HI_PRIORITY = 0x59u32,
            DBDISP_ESP_LEDBG_EM_AUTO_REQUESTNSFLARE_DISP = 0x52u32,
            DBDISP_ESP_LENSFLARE_OFF = 0x5au32,
            DBDISP_ESP_LIGHT_DISP = 0x53u32,
            DBDISP_ESP_LIGHT_OFF = 0x54u32,
            DBDISP_ESP_LINECHECK = 0x60u32,
            DBDISP_ESP_MODEL_OFF = 0x55u32,
            DBDISP_ESP_NO_DISP = 0x4u32,
            DBDISP_ESP_NO_MODEL_OFF = 0x56u32,
            DBDISP_ESP_OCCLUSION_RATE = 0x67u32,
            DBDISP_ESP_PROFILE = 0x61u32,
            DBDISP_ESP_RESOLVE_OFF = 0x64u32,
            DBDISP_ESP_SHELLPOLYGON_OFF = 0x63u32,
            DBDISP_ESP_STRIP_OFF = 0x68u32,
            DBDISP_ESP_WORK = 0x50u32,
            DBDISP_ETCOBJ_NO_DISP = 0x3u32,
            DBDISP_ETC_CAM_DIS = 0x32u32,
            DBDISP_EVENT_CAPTURE = 0xc6u32,
            DBDISP_FILTER_ATDISP = 0x14u32,
            DBDISP_FILTER_NO_DISP = 0x7u32,
            DBDISP_FISHING_AREA = 0x39u32,
            DBDISP_FOG_NO_DISP = 0x43u32,
            DBDISP_FRAME_RATE_EMERGENCY = 0x38u32,
            DBDISP_GAMEFLAG = 0x1cu32,
            DBDISP_GA_ATARI_DISP = 0x1au32,
            DBDISP_INSTANCINGREGION = 0x16u32,
            DBDISP_LIGHT = 0x3bu32,
            DBDISP_LIGHT_NO_DISP = 0xau32,
            DBDISP_LOD_BOUNDING_VOULME = 0x23u32,
            DBDISP_MAKER = 0x3cu32,
            DBDISP_MANUAL_CULLING_PL = 0xc5u32,
            DBDISP_MEM_BUFFER = 0x49u32,
            DBDISP_MEM_DEBUG = 0x4cu32,
            DBDISP_MEM_FILE = 0x4au32,
            DBDISP_MEM_GPURWBUFFER = 0x4du32,
            DBDISP_MEM_TEXTURE = 0x4bu32,
            DBDISP_MEM_WORK = 0x48u32,
            DBDISP_MOTION_BLUR = 0x18u32,
            DBDISP_NO_DISP_EM_AT = 0x2au32,
            DBDISP_NO_DISP_EM_DM = 0x28u32,
            DBDISP_NO_DISP_HAP_LAYOUT = 0x21u32,
            DBDISP_NO_DISP_PL_AT = 0x29u32,
            DBDISP_NO_DISP_PL_DM = 0x27u32,
            DBDISP_NO_DRAW_ZMAP = 0x41u32,
            DBDISP_OBJ_HIT_DISP = 0x11u32,
            DBDISP_OBJ_ID = 0x33u32,
            DBDISP_OBJ_NO_DISP = 0x0u32,
            DBDISP_PARTSSPRING = 0x3du32,
            DBDISP_PARTS_INFO = 0x3eu32,
            DBDISP_PARTS_INFO_SPECIAL = 0x3fu32,
            DBDISP_PHASEINFO = 0x1bu32,
            DBDISP_PL_NO_DISP = 0x1u32,
            DBDISP_PL_SEQ_FLAG_DISP = 0x31u32,
            DBDISP_POINTLIGHT_OFF = 0x8eu32,
            DBDISP_POLYGON_OCCLUDER = 0x40u32,
            DBDISP_REGIONAL_AREA_DISP = 0x80u32,
            DBDISP_SCE_AT_DISP = 0x13u32,
            DBDISP_SCOBJ_NO_DISP = 0xfu32,
            DBDISP_SCR_HIT_AABB_DISP = 0xc0u32,
            DBDISP_SCR_HIT_COL_CK_DISP = 0xc3u32,
            DBDISP_SCR_HIT_COL_WNO_DISP = 0xc1u32,
            DBDISP_SCR_HIT_CURRENT_DISP = 0xc2u32,
            DBDISP_SCR_HIT_DISP = 0x12u32,
            DBDISP_SCR_NO_DISP = 0x5u32,
            DBDISP_SHADER_SETTING_INFO = 0x34u32,
            DBDISP_SHADER_SETTING_LIST = 0x35u32,
            DBDISP_SHADER_SETTING_MODEL = 0x37u32,
            DBDISP_SHADE_COL_DISP = 0x2bu32,
            DBDISP_SHADOW_MODEL_DISP = 0x44u32,
            DBDISP_SHADOW_NO_DISP = 0x8u32,
            DBDISP_SOUND_ANYTIME_METER = 0x76u32,
            DBDISP_SOUND_AREA_BGM = 0x72u32,
            DBDISP_SOUND_AREA_EFFECT = 0x71u32,
            DBDISP_SOUND_AREA_SE = 0x70u32,
            DBDISP_SOUND_CHARA_TYPE = 0x7cu32,
            DBDISP_SOUND_INFO = 0x75u32,
            DBDISP_SOUND_MAP_HEX = 0x7eu32,
            DBDISP_SOUND_MATERIAL_GRAPH = 0x7du32,
            DBDISP_SOUND_SAMPLE_SPECTRUM = 0x7fu32,
            DBDISP_SOUND_SE_DISTANCE = 0x74u32,
            DBDISP_SOUND_SE_OBJECT = 0x73u32,
            DBDISP_SOUND_STREAM_LOG = 0x77u32,
            DBDISP_SOUND_VOICE_CALL = 0x7bu32,
            DBDISP_SPOTLIGHT_OFF = 0x8fu32,
            DBDISP_SSAO_OFF = 0x46u32,
            DBDISP_SSLB_OFF = 0x45u32,
            DBDISP_TONEMAP_EXPOSURE = 0x4fu32,
            DBDISP_UI_FILTER_OFF = 0xa1u32,
            DBDISP_UI_HUD_25D_OFF = 0xa0u32,
            DBDISP_UI_NO_DISP = 0x6u32,
            DBDISP_VLE_OFF = 0x4eu32,
            DBDISP_WET_CHECK = 0x26u32,
            DBDISP_WP_NO_DISP = 0xbu32,
            DBGDISP_IK = 0x2eu32,
            DBGDISP_ROUTE = 0x2fu32,
        });
        crate :: c_enum ! (DBDISP_FLAGS_BITS_0 : u32 {
            DBDISP_ATDM_HIT_DISP = 0x8000u32,
            DBDISP_BAOBJ_NO_DISP = 0x40000u32,
            DBDISP_BEHAVIOR_INFO = 0x40u32,
            DBDISP_BEHAVIOR_SCR_HIT_DISP = 0x1u32,
            DBDISP_BGOBJ_NO_DISP = 0x80000u32,
            DBDISP_BHOBJ_NO_DISP = 0x20000u32,
            DBDISP_CAMERA = 0x4u32,
            DBDISP_CHARAPROXY = 0x2u32,
            DBDISP_CUBEMAP_ATDISP = 0x400u32,
            DBDISP_DBPRIM_NO_DISP = 0x400000u32,
            DBDISP_DRAW_TEST = 0x100u32,
            DBDISP_EM_NO_DISP = 0x20000000u32,
            DBDISP_ESP_NO_DISP = 0x8000000u32,
            DBDISP_ETCOBJ_NO_DISP = 0x10000000u32,
            DBDISP_FILTER_ATDISP = 0x800u32,
            DBDISP_FILTER_NO_DISP = 0x1000000u32,
            DBDISP_GAMEFLAG = 0x8u32,
            DBDISP_GA_ATARI_DISP = 0x20u32,
            DBDISP_INSTANCINGREGION = 0x200u32,
            DBDISP_LIGHT_NO_DISP = 0x200000u32,
            DBDISP_MOTION_BLUR = 0x80u32,
            DBDISP_NONE = 0x0u32,
            DBDISP_OBJ_HIT_DISP = 0x4000u32,
            DBDISP_OBJ_NO_DISP = 0x80000000u32,
            DBDISP_PHASEINFO = 0x10u32,
            DBDISP_PL_NO_DISP = 0x40000000u32,
            DBDISP_SCE_AT_DISP = 0x1000u32,
            DBDISP_SCOBJ_NO_DISP = 0x10000u32,
            DBDISP_SCR_HIT_DISP = 0x2000u32,
            DBDISP_SCR_NO_DISP = 0x4000000u32,
            DBDISP_SHADOW_NO_DISP = 0x800000u32,
            DBDISP_UI_NO_DISP = 0x2000000u32,
            DBDISP_WP_NO_DISP = 0x100000u32,
        });
        crate :: c_enum ! (DBDISP_FLAGS_BITS_3 : u32 {
            DBDISP_PAUSE_CAMERA = 0x200u32,
            DBDISP_STOP_ESP = 0x8000000u32,
            DBDISP_STOP_OBJ_UPDATE = 0x80000000u32,
        });
        crate :: c_enum ! (DBGRAPHIC_FLAG : u32 {
            DBGRAPHIC_4_ANISO = 0xau32,
            DBGRAPHIC_AIR_SCATTERING_OFF = 0x46u32,
            DBGRAPHIC_ALBEDO_SHADER = 0x50u32,
            DBGRAPHIC_BUFFERCLEAR_COLORBLACK = 0x85u32,
            DBGRAPHIC_CAM_FAR_LONG = 0x6du32,
            DBGRAPHIC_COLOR_ALPHA_SHADER = 0x54u32,
            DBGRAPHIC_COLOR_SHADER = 0x53u32,
            DBGRAPHIC_CUBE_MAP_GLAY = 0x59u32,
            DBGRAPHIC_CUTMODEL_STENCIL_VIEW = 0xeu32,
            DBGRAPHIC_DEFERRED_OFF = 0x31u32,
            DBGRAPHIC_DISP_STOP_SCR = 0x68u32,
            DBGRAPHIC_DIST_LOST_OFF = 0x60u32,
            DBGRAPHIC_DRAW_ALPHA_ONLY = 0x10u32,
            DBGRAPHIC_DRAW_BLUR_MODEL = 0x14u32,
            DBGRAPHIC_DRAW_PUNCH_ONLY = 0x11u32,
            DBGRAPHIC_DRAW_SHADOW_CAST = 0x12u32,
            DBGRAPHIC_DRAW_SHADOW_REC = 0x13u32,
            DBGRAPHIC_EFFECTSHADER_DOWNGRADE = 0x84u32,
            DBGRAPHIC_EFFECTSHADER_PERFORMANCE = 0xdu32,
            DBGRAPHIC_ENLIGHTEN_CUBEVOLUME_DISP = 0x8eu32,
            DBGRAPHIC_ENLIGHTEN_CUBE_OFF = 0x89u32,
            DBGRAPHIC_ENLIGHTEN_IRRADIANCE_DISP = 0x8au32,
            DBGRAPHIC_ENLIGHTEN_IRRADIANCE_OFF = 0x87u32,
            DBGRAPHIC_ENLIGHTEN_SUSPEND = 0x88u32,
            DBGRAPHIC_ENLIGHTEN_TEXTURE_SHOT = 0x82u32,
            DBGRAPHIC_ENLIGHTEN_TEXTURE_SHOT2 = 0x8du32,
            DBGRAPHIC_ENL_IRRADIANCE_CUBE = 0x7au32,
            DBGRAPHIC_FAR_LOST_40M = 0x62u32,
            DBGRAPHIC_FAR_LOST_80M = 0x61u32,
            DBGRAPHIC_FORCE_PREEFF_RESOLVE = 0x83u32,
            DBGRAPHIC_GA_AREA_OFF = 0x33u32,
            DBGRAPHIC_GA_KEEP_EXIT = 0x64u32,
            DBGRAPHIC_GI_KYOUSEI_UPDATE = 0x45u32,
            DBGRAPHIC_GI_OFF = 0x42u32,
            DBGRAPHIC_GI_ONLY = 0x44u32,
            DBGRAPHIC_GI_SPHERE_DISP = 0x43u32,
            DBGRAPHIC_GLARE_DISP = 0x7u32,
            DBGRAPHIC_G_BUFFER_CLEAR = 0x32u32,
            DBGRAPHIC_HDAO_OFF = 0x4au32,
            DBGRAPHIC_HIGH_LOD_FIXED = 0x3u32,
            DBGRAPHIC_HISTOGRAM_ON = 0x4cu32,
            DBGRAPHIC_HI_RESOLUTION = 0x65u32,
            DBGRAPHIC_LIGHTMAP_ONLY = 0x5au32,
            DBGRAPHIC_LIGHT_MOVE = 0x86u32,
            DBGRAPHIC_LOD_CUBEMAP_OFF = 0x72u32,
            DBGRAPHIC_LOD_DRAW = 0xfu32,
            DBGRAPHIC_LOD_LEVEL2 = 0x74u32,
            DBGRAPHIC_LOD_LEVEL3 = 0x75u32,
            DBGRAPHIC_LOD_NORMAL_OFF = 0x71u32,
            DBGRAPHIC_LOD_SHADER_UPDATE = 0x70u32,
            DBGRAPHIC_LOD_SPECULAR_OFF = 0x73u32,
            DBGRAPHIC_LOW_LOD_FIXED = 0x4u32,
            DBGRAPHIC_MID_RESOLUTION = 0x66u32,
            DBGRAPHIC_MIP_MAX_ON = 0xbu32,
            DBGRAPHIC_MODEL_QUERY_KEEP = 0x39u32,
            DBGRAPHIC_MODEL_QUERY_OFF = 0x38u32,
            DBGRAPHIC_MTX_NO_UPDATE = 0x81u32,
            DBGRAPHIC_NOAA_RESOLUTION = 0x4eu32,
            DBGRAPHIC_NODRAW_DEFERRED = 0x23u32,
            DBGRAPHIC_NODRAW_MODEL_OT = 0x22u32,
            DBGRAPHIC_NODRAW_PRESORT3D = 0x24u32,
            DBGRAPHIC_NODRAW_RESOLVEAFTER3D = 0x25u32,
            DBGRAPHIC_NODRAW_SHADOW_CAST = 0x20u32,
            DBGRAPHIC_NODRAW_SHADOW_RCV = 0x21u32,
            DBGRAPHIC_NODRAW_SORT3D = 0x26u32,
            DBGRAPHIC_NODRAW_SORT3D_2 = 0x30u32,
            DBGRAPHIC_NORMAL_SHADER = 0x51u32,
            DBGRAPHIC_NORMAL_TEX_SHADER = 0x52u32,
            DBGRAPHIC_NO_ALBEDO = 0x58u32,
            DBGRAPHIC_NO_ANISO = 0x9u32,
            DBGRAPHIC_NO_LIGHTMAP = 0x57u32,
            DBGRAPHIC_OBJ_SHADOW_RECEIVE_OFF = 0x6cu32,
            DBGRAPHIC_OCCLUDER_NO_DRAW = 0x63u32,
            DBGRAPHIC_SAFETYNET_START = 0x47u32,
            DBGRAPHIC_SCREEN_FRAME = 0x8u32,
            DBGRAPHIC_SHADER_PERFORMANCE = 0x2u32,
            DBGRAPHIC_SHADER_TEST = 0x4fu32,
            DBGRAPHIC_SHADOW_NEWCULL_OFF = 0x67u32,
            DBGRAPHIC_SIMPLE_GRAPHIC = 0x0u32,
            DBGRAPHIC_SIMPLE_SHADER = 0x1u32,
            DBGRAPHIC_SKY_LIGHT_OFF = 0x8cu32,
            DBGRAPHIC_SSAOMAP_DISP = 0x41u32,
            DBGRAPHIC_SSLBMAP_DISP = 0x40u32,
            DBGRAPHIC_STP_SHADOWCAM_VFCUL = 0xcu32,
            DBGRAPHIC_TANGENT_SHADER = 0x56u32,
            DBGRAPHIC_TEXTURE_BLUR = 0x49u32,
            DBGRAPHIC_TEXTURE_BLUR_CAM_ON = 0x4bu32,
            DBGRAPHIC_TEXTURE_DENSITY_CK = 0x6u32,
            DBGRAPHIC_TEXTURE_LV_CK = 0x5u32,
            DBGRAPHIC_TEXTURE_SHOT_JUMPONLY = 0x8bu32,
            DBGRAPHIC_TEXTURE_SIZE = 0x4du32,
            DBGRAPHIC_TOOL_WRITE_OFF = 0x80u32,
            DBGRAPHIC_UI_SIMPLE_SHADER = 0x90u32,
            DBGRAPHIC_UV_SHADER = 0x55u32,
            DBGRAPHIC_VARIABLE_RESOLUTION_LV1 = 0x34u32,
            DBGRAPHIC_VARIABLE_RESOLUTION_LV2 = 0x35u32,
            DBGRAPHIC_VARIABLE_RESOLUTION_LV3 = 0x36u32,
            DBGRAPHIC_WIRE_FRAME_MODE = 0x15u32,
        });
        crate :: c_enum ! (DBGRAPHIC_FLAGS_BITS_0 : u32 {
            DBGRAPHIC_4_ANISO = 0x200000u32,
            DBGRAPHIC_CUTMODEL_STENCIL_VIEW = 0x20000u32,
            DBGRAPHIC_DRAW_ALPHA_ONLY = 0x8000u32,
            DBGRAPHIC_DRAW_BLUR_MODEL = 0x800u32,
            DBGRAPHIC_DRAW_PUNCH_ONLY = 0x4000u32,
            DBGRAPHIC_DRAW_SHADOW_CAST = 0x2000u32,
            DBGRAPHIC_DRAW_SHADOW_REC = 0x1000u32,
            DBGRAPHIC_EFFECTSHADER_PERFORMANCE = 0x40000u32,
            DBGRAPHIC_GLARE_DISP = 0x1000000u32,
            DBGRAPHIC_HIGH_LOD_FIXED = 0x10000000u32,
            DBGRAPHIC_LOD_DRAW = 0x10000u32,
            DBGRAPHIC_LOW_LOD_FIXED = 0x8000000u32,
            DBGRAPHIC_MIP_MAX_ON = 0x100000u32,
            DBGRAPHIC_NO_ANISO = 0x400000u32,
            DBGRAPHIC_SCREEN_FRAME = 0x800000u32,
            DBGRAPHIC_SHADER_PERFORMANCE = 0x20000000u32,
            DBGRAPHIC_SIMPLE_GRAPHIC = 0x80000000u32,
            DBGRAPHIC_SIMPLE_SHADER = 0x40000000u32,
            DBGRAPHIC_STP_SHADOWCAM_VFCUL = 0x80000u32,
            DBGRAPHIC_TEXTURE_DENSITY_CK = 0x2000000u32,
            DBGRAPHIC_TEXTURE_LV_CK = 0x4000000u32,
            DBGRAPHIC_WIRE_FRAME_MODE = 0x400u32,
        });
        crate :: c_enum ! (DBG_FLAG : u32 {
            DBG_2B_BREAK = 0x6cu32,
            DBG_2B_SETUP_1MIN = 0xe7u32,
            DBG_3DMAP_VISIBLE = 0xa5u32,
            DBG_9SCTRL_MODE_B = 0xa3u32,
            DBG_ADD_PLAYTIME_15MINUTES = 0xa7u32,
            DBG_AFTERCLEARANCE_DBMENU_ENABLE = 0xa6u32,
            DBG_AUTO_JUMP_TEST_MODE = 0x76u32,
            DBG_AUTO_PLAY = 0x7cu32,
            DBG_AUTO_PLAY_LOCAL = 0x7du32,
            DBG_BEHAVIOR_SINGLE = 0x26u32,
            DBG_BGM_8BIT_TEST = 0xf5u32,
            DBG_BGM_CHORUS_EFX = 0xf1u32,
            DBG_BGM_HOLY_EFX = 0xf0u32,
            DBG_BGM_PITCH_SHIFT_M = 0xf3u32,
            DBG_BGM_PITCH_SHIFT_P = 0xf2u32,
            DBG_BGM_POD_TEMPO_SCALING = 0xf8u32,
            DBG_BGM_RECORD_EFX = 0xf6u32,
            DBG_BGM_TIME_STRETCH_SLOW = 0xf4u32,
            DBG_BGM_TRY_VOCAL_ON = 0xf7u32,
            DBG_BUDDY_OFF = 0x64u32,
            DBG_CAMERA_MODE = 0x0u32,
            DBG_CAM_ADJUST_OFF = 0x21u32,
            DBG_CAM_INFO_DISP = 0x5u32,
            DBG_CAM_MODE_028 = 0x63u32,
            DBG_CAM_MODE_OBJ = 0x1u32,
            DBG_CAM_MODE_SCR = 0x2u32,
            DBG_CAM_VIEW_UNDER_COL_CK = 0x20u32,
            DBG_CAPTURE_WITH_UI = 0x71u32,
            DBG_CLEARFLAG_ON = 0xbdu32,
            DBG_CLEAR_COLOR_CUSTOM = 0xbfu32,
            DBG_COUTINUOUS_COMBO = 0x3du32,
            DBG_DBCAM_INFO_DISP = 0x6u32,
            DBG_DBGSTRING_NODISP = 0xcu32,
            DBG_DEBUG_MENU_BTN_NO_R1 = 0x13u32,
            DBG_DEBUG_ROOM_JUMP = 0x12u32,
            DBG_DECORPSE_BODY = 0xa2u32,
            DBG_DISPLAY_CORPSE_PARAMETER = 0xb6u32,
            DBG_DLC00_MOUNT = 0xd2u32,
            DBG_DLC01_MOUNT = 0xd3u32,
            DBG_DLC02_MOUNT = 0xd4u32,
            DBG_DLC03_MOUNT = 0xd5u32,
            DBG_DLC04_MOUNT = 0xd6u32,
            DBG_DLC05_MOUNT = 0xd7u32,
            DBG_DLC06_MOUNT = 0xd8u32,
            DBG_DLC07_MOUNT = 0xd9u32,
            DBG_DLC08_MOUNT = 0xdau32,
            DBG_DLC09_MOUNT = 0xdbu32,
            DBG_DLC10_MOUNT = 0xdcu32,
            DBG_DLC11_MOUNT = 0xddu32,
            DBG_DLC12_MOUNT = 0xdeu32,
            DBG_DVD_FAST_STARTUP = 0x2au32,
            DBG_DVD_TIME = 0x29u32,
            DBG_DVD_TIME_RECORD = 0x2bu32,
            DBG_EFFECT_AUTODIECHECK = 0xd0u32,
            DBG_EFFECT_GPUBULLET_NO_SORT = 0x8fu32,
            DBG_EFFECT_HITEFFECT_AUTO = 0xd1u32,
            DBG_EFFECT_SCRCAPMODE = 0x4u32,
            DBG_EM_BRAND = 0x48u32,
            DBG_EM_CONTROLHACK = 0x49u32,
            DBG_EM_DELAYED_VIRUS_TEST = 0x67u32,
            DBG_EM_EMP_TEST = 0x58u32,
            DBG_EM_HACKING_REACTION_TEST = 0x4cu32,
            DBG_EM_HP_DISP = 0xaeu32,
            DBG_EM_INSTANT_DEATH = 0x42u32,
            DBG_EM_LEVELUP_ESP = 0x4bu32,
            DBG_EM_MANY_DAMAGE = 0x45u32,
            DBG_EM_NO_ATTACK = 0x47u32,
            DBG_EM_NO_CHANGE_REACTION = 0x4du32,
            DBG_EM_NO_DAMAGE = 0x40u32,
            DBG_EM_NO_STUN = 0x46u32,
            DBG_EM_SELECT = 0x43u32,
            DBG_EM_STUN_MAX = 0x44u32,
            DBG_EM_TEAM = 0x4au32,
            DBG_EM_WAIT_MODE = 0x41u32,
            DBG_ERASE_MEMORY_MAP = 0xeu32,
            DBG_ERASE_SYSTEM_PAGE = 0xdu32,
            DBG_ESPRAYCAST_IGNORE = 0x6du32,
            DBG_ESP_CHECK_MODE = 0xb3u32,
            DBG_ESP_DEBUG_DISP = 0x18u32,
            DBG_ESP_I_MULTI_THREAD_OFF = 0x1eu32,
            DBG_ESP_MULTI_THREAD_OFF = 0x1au32,
            DBG_ESP_SCREEN_NODISP = 0x19u32,
            DBG_ESP_TOOL = 0x8u32,
            DBG_ESP_TRANS_CREATE_ORDER_OFF = 0x1fu32,
            DBG_ESP_T_MULTI_THREAD_OFF = 0x1bu32,
            DBG_EVENTSKIP_FORCE = 0xb1u32,
            DBG_EVENT_TEST_DRAW = 0x5bu32,
            DBG_EXPERRIENTSHADER_CHANGE = 0x88u32,
            DBG_FASTTRAVEL_OLD = 0xecu32,
            DBG_FASTTRAVEL_TEST = 0xe8u32,
            DBG_FILE_READ_LOG = 0x74u32,
            DBG_FISH_TEST = 0xbeu32,
            DBG_GA_TOOL = 0xau32,
            DBG_GI_TOOL = 0x59u32,
            DBG_GPUBULLET_BITONICSORTCPU = 0x84u32,
            DBG_HACKING_ACCELERATION = 0x65u32,
            DBG_HACK_PASSIVE = 0x7au32,
            DBG_HAP_DEVELOPMENT_MODE = 0x2cu32,
            DBG_HAP_LEVEL_BIND = 0xb9u32,
            DBG_HAP_TEST = 0x2du32,
            DBG_HAP_TOOL_USE_MEMO = 0x2eu32,
            DBG_HONDA = 0x77u32,
            DBG_IN_CUBEMAP_CAPTURE_MODE = 0x23u32,
            DBG_ITEM_TEST = 0x66u32,
            DBG_KAMAKAMI = 0x90u32,
            DBG_KEYBOARDPAD_ON = 0x73u32,
            DBG_LOW_MAP_DISABLE = 0xe0u32,
            DBG_LOW_MAP_ONLY = 0xe2u32,
            DBG_MAILBOX_TEST = 0xedu32,
            DBG_MANUAL_CULLING_DISABLE = 0xe1u32,
            DBG_MOT_CAM_OFF = 0x1du32,
            DBG_MOUSEMODE_OFF = 0x72u32,
            DBG_NETWORK_MENU_ON = 0xbcu32,
            DBG_NOT_LIMIT_CORPSE_NUMBER = 0xb4u32,
            DBG_NOUSESPU_ESPJOBMOVESPU = 0x80u32,
            DBG_NOUSESPU_ESPJOBPRETRANSSPU = 0x81u32,
            DBG_NOUSESPU_MODELTRANS = 0x83u32,
            DBG_NOUSESPU_MODELUPDATEPARTS_MTX = 0x82u32,
            DBG_NOUSE_MENU_BAR = 0x17u32,
            DBG_NO_CAMERA_MOUSE = 0x56u32,
            DBG_NO_TIME_LIMIT_CHIP_EFFECT = 0xb5u32,
            DBG_NPC_SEDACTIVE = 0x4eu32,
            DBG_OBJ_TRANS_SINGLE = 0x27u32,
            DBG_OKABE = 0x6fu32,
            DBG_ONISHI = 0x60u32,
            DBG_PAD_KEYBOARD = 0x25u32,
            DBG_PAD_REPLACE = 0x24u32,
            DBG_PASSIVESKILL_TEST = 0xebu32,
            DBG_PERMIT_STEP_MODE_USE_WND = 0x5fu32,
            DBG_PLAYER_INVINCIBLE = 0x31u32,
            DBG_PLAYER_NO_DAMAGE = 0x30u32,
            DBG_PLAYGO_TEST = 0x75u32,
            DBG_PLAYRECORD_OPEN = 0xb2u32,
            DBG_PL_9S_HACKING = 0x3au32,
            DBG_PL_AUTO_PLAY = 0xa9u32,
            DBG_PL_CAM_CHECK_HIT_ON = 0x3fu32,
            DBG_PL_DAMAGE_TEST = 0x4fu32,
            DBG_PL_DIE = 0x36u32,
            DBG_PL_FAST_MOVE = 0x34u32,
            DBG_PL_FRONT_CAPSULE_CK = 0x5au32,
            DBG_PL_GAUGE_MUGEN = 0x33u32,
            DBG_PL_HACKING_TEST = 0xafu32,
            DBG_PL_HAIR_COLOR_TEST = 0x8eu32,
            DBG_PL_HP_1 = 0x35u32,
            DBG_PL_LOW_CUBE_MAP_CHECK = 0x1cu32,
            DBG_PL_LV_CHG = 0x39u32,
            DBG_PL_LV_FIX = 0x38u32,
            DBG_PL_MUGEN_JUMP = 0x37u32,
            DBG_PL_SHOT_PLANE_BATTLE_B = 0xadu32,
            DBG_PL_SHOT_PLANE_DISP = 0xabu32,
            DBG_PL_SHOT_PLANE_OFF = 0xaau32,
            DBG_PL_SHOT_PLANE_SCR_B = 0xacu32,
            DBG_PL_SLOW_MUGEN = 0x32u32,
            DBG_PL_SP_WAIT_IGNORE = 0x3eu32,
            DBG_PL_WEP_LV_CHG = 0x2fu32,
            DBG_PL_WEP_LV_MAX = 0x5eu32,
            DBG_PROCESS_BAR_DISP = 0x15u32,
            DBG_PROCESS_BAR_NO_AVE = 0x16u32,
            DBG_QUEST_TEST = 0xeeu32,
            DBG_RELOAD_ON = 0x14u32,
            DBG_RYOUICHI = 0x70u32,
            DBG_SCENE_CAPTURE = 0x5cu32,
            DBG_SCENE_CAPTURE_READY = 0x5du32,
            DBG_SCREEN_CAPTURE = 0x11u32,
            DBG_SCR_SHOT_CONSTANT = 0x52u32,
            DBG_SCR_SHOT_DISTANTVIEW = 0x54u32,
            DBG_SCR_SHOT_ESP_LIGHT = 0x53u32,
            DBG_SCR_SHOT_TOOL = 0x51u32,
            DBG_SET_ALL_ACTIVESKILL = 0xeau32,
            DBG_SET_ALL_WEAPON = 0xe9u32,
            DBG_SET_UPLOAD_60DAY_IN_AVANCE = 0xe6u32,
            DBG_SET_UPLOAD_7DAY_IN_AVANCE = 0xe5u32,
            DBG_SLOW_RATE_30 = 0x3cu32,
            DBG_SOUND_DISABLE_AREA = 0xc6u32,
            DBG_SOUND_DISABLE_REFLECTION = 0xc7u32,
            DBG_SOUND_MUTE_BGM = 0xc3u32,
            DBG_SOUND_MUTE_ENV = 0xc5u32,
            DBG_SOUND_MUTE_MASTER = 0xc1u32,
            DBG_SOUND_MUTE_SE = 0xc2u32,
            DBG_SOUND_MUTE_VOICE = 0xc4u32,
            DBG_SOUND_NON_VOLATILE = 0xc9u32,
            DBG_SOUND_OFF_SE_CULL = 0xc8u32,
            DBG_SOUND_TOOL = 0x9u32,
            DBG_SOUND_WWISE_COMM = 0xc0u32,
            DBG_STAFFROLL_DUMMY_DOWNLOAD = 0xa0u32,
            DBG_STEP_ADVANCE = 0x10u32,
            DBG_STEP_MODE = 0xfu32,
            DBG_STOP_TEX_READ = 0x55u32,
            DBG_STP_UPDATE_PAD = 0x7eu32,
            DBG_STRONG_ATK_SP = 0x22u32,
            DBG_SUPPLY_CHECK_ON = 0xb7u32,
            DBG_SUPPORT_MSG_KR = 0xbbu32,
            DBG_SUPPORT_MSG_TW = 0xbau32,
            DBG_TIME_CRUNCH = 0xa1u32,
            DBG_TIME_CRUNCH_SUPPLY = 0xb8u32,
            DBG_TITLE_TEST = 0xefu32,
            DBG_TOOL_MODE = 0x7u32,
            DBG_TOOL_SLOW_MODE = 0x50u32,
            DBG_TRAILER_CAPTURE_MODE = 0x3u32,
            DBG_UI_DETAIL_LOG = 0x91u32,
            DBG_UI_DISP_EXPGAUGE = 0x96u32,
            DBG_UI_EMLIST_COMPLETE = 0x99u32,
            DBG_UI_FILTER_BREAK = 0x7bu32,
            DBG_UI_FILTER_EMP = 0x7fu32,
            DBG_UI_FISHLIST_COMPLETE = 0x98u32,
            DBG_UI_GAUSS_NODISP = 0x95u32,
            DBG_UI_LOG = 0xa4u32,
            DBG_UI_MASK_NODISP = 0x94u32,
            DBG_UI_NAMEENTRY = 0x92u32,
            DBG_UI_NOVEL_OPEN = 0x9bu32,
            DBG_UI_NO_MODE_CHANGE = 0x79u32,
            DBG_UI_PADMODE_FORCE = 0x9du32,
            DBG_UI_PASSIVE_SKILL_ON = 0x97u32,
            DBG_UI_SINGLE_TRANS = 0x9fu32,
            DBG_UI_SINGLE_UPDATE = 0x9eu32,
            DBG_UI_TUTORIAL_OPEN = 0x9au32,
            DBG_UI_VIEW_HEX = 0x9cu32,
            DBG_UI_WIREFRAME = 0x93u32,
            DBG_UNSTABLE_SLOW_RATE = 0xcfu32,
            DBG_USE_QA_LEADERBORAD = 0xe4u32,
            DBG_VARIABLE_FRAME_DISABLE = 0x3bu32,
            DBG_VIEW_MOT = 0x6bu32,
            DBG_WAGATSUMA = 0x61u32,
            DBG_WAGATSUMA_FLIGHTMODE_SPEED = 0x6au32,
            DBG_WAGATSUMA_FLIGHT_UNIT = 0x62u32,
            DBG_WAGATSUMA_JUMPHEIGHT_TEST = 0x68u32,
            DBG_WAGATSUMA_ONLYSEQ_2 = 0x69u32,
            DBG_WASADADEBUG_0 = 0x85u32,
            DBG_WASADADEBUG_1 = 0x86u32,
            DBG_WASADADEBUG_2 = 0x87u32,
            DBG_WASADADEBUG_4 = 0x89u32,
            DBG_WASADADEBUG_5 = 0x8au32,
            DBG_WASADADEBUG_6 = 0x8bu32,
            DBG_WASADADEBUG_7 = 0x8cu32,
            DBG_WINDOWCTL_NO_ABTN = 0xbu32,
            DBG_YASUI_HACK_AUTO_SHOOT = 0x6eu32,
            DBG_YASUI_MINIMAP = 0x78u32,
        });
        crate :: c_enum ! (DBG_FLAGS_BITS_0 : u32 {
            DBG_CAMERA_MODE = 0x80000000u32,
            DBG_CAM_INFO_DISP = 0x4000000u32,
            DBG_CAM_MODE_OBJ = 0x40000000u32,
            DBG_CAM_MODE_SCR = 0x20000000u32,
            DBG_DBCAM_INFO_DISP = 0x2000000u32,
            DBG_DBGSTRING_NODISP = 0x80000u32,
            DBG_DEBUG_MENU_BTN_NO_R1 = 0x1000u32,
            DBG_DEBUG_ROOM_JUMP = 0x2000u32,
            DBG_EFFECT_SCRCAPMODE = 0x8000000u32,
            DBG_ERASE_MEMORY_MAP = 0x20000u32,
            DBG_ERASE_SYSTEM_PAGE = 0x40000u32,
            DBG_ESP_DEBUG_DISP = 0x80u32,
            DBG_ESP_I_MULTI_THREAD_OFF = 0x2u32,
            DBG_ESP_MULTI_THREAD_OFF = 0x20u32,
            DBG_ESP_SCREEN_NODISP = 0x40u32,
            DBG_ESP_TOOL = 0x800000u32,
            DBG_ESP_TRANS_CREATE_ORDER_OFF = 0x1u32,
            DBG_ESP_T_MULTI_THREAD_OFF = 0x10u32,
            DBG_GA_TOOL = 0x200000u32,
            DBG_MOT_CAM_OFF = 0x4u32,
            DBG_NONE = 0x0u32,
            DBG_NOUSE_MENU_BAR = 0x100u32,
            DBG_PL_LOW_CUBE_MAP_CHECK = 0x8u32,
            DBG_PROCESS_BAR_DISP = 0x400u32,
            DBG_PROCESS_BAR_NO_AVE = 0x200u32,
            DBG_RELOAD_ON = 0x800u32,
            DBG_SCREEN_CAPTURE = 0x4000u32,
            DBG_SOUND_TOOL = 0x400000u32,
            DBG_STEP_ADVANCE = 0x8000u32,
            DBG_STEP_MODE = 0x10000u32,
            DBG_TOOL_MODE = 0x1000000u32,
            DBG_TRAILER_CAPTURE_MODE = 0x10000000u32,
            DBG_WINDOWCTL_NO_ABTN = 0x100000u32,
        });
        crate :: c_enum ! (DBG_FLAGS_BITS_1 : u32 {
            DBG_BEHAVIOR_SINGLE = 0x2000000u32,
            DBG_CAM_ADJUST_OFF = 0x40000000u32,
            DBG_CAM_VIEW_UNDER_COL_CK = 0x80000000u32,
            DBG_COUTINUOUS_COMBO = 0x4u32,
            DBG_DVD_FAST_STARTUP = 0x200000u32,
            DBG_DVD_TIME = 0x400000u32,
            DBG_DVD_TIME_RECORD = 0x100000u32,
            DBG_HAP_DEVELOPMENT_MODE = 0x80000u32,
            DBG_HAP_TEST = 0x40000u32,
            DBG_HAP_TOOL_USE_MEMO = 0x20000u32,
            DBG_IN_CUBEMAP_CAPTURE_MODE = 0x10000000u32,
            DBG_OBJ_TRANS_SINGLE = 0x1000000u32,
            DBG_PAD_KEYBOARD = 0x4000000u32,
            DBG_PAD_REPLACE = 0x8000000u32,
            DBG_PLAYER_INVINCIBLE = 0x4000u32,
            DBG_PLAYER_NO_DAMAGE = 0x8000u32,
            DBG_PL_9S_HACKING = 0x20u32,
            DBG_PL_CAM_CHECK_HIT_ON = 0x1u32,
            DBG_PL_DIE = 0x200u32,
            DBG_PL_FAST_MOVE = 0x800u32,
            DBG_PL_GAUGE_MUGEN = 0x1000u32,
            DBG_PL_HP_1 = 0x400u32,
            DBG_PL_LV_CHG = 0x40u32,
            DBG_PL_LV_FIX = 0x80u32,
            DBG_PL_MUGEN_JUMP = 0x100u32,
            DBG_PL_SLOW_MUGEN = 0x2000u32,
            DBG_PL_SP_WAIT_IGNORE = 0x2u32,
            DBG_PL_WEP_LV_CHG = 0x10000u32,
            DBG_SLOW_RATE_30 = 0x8u32,
            DBG_STRONG_ATK_SP = 0x20000000u32,
            DBG_VARIABLE_FRAME_DISABLE = 0x10u32,
        });
        crate :: c_enum ! (DBG_FLAGS_BITS_2 : u32 {
            DBG_EM_BRAND = 0x800000u32,
            DBG_EM_CONTROLHACK = 0x400000u32,
            DBG_EM_EMP_TEST = 0x80u32,
            DBG_EM_HACKING_REACTION_TEST = 0x80000u32,
            DBG_EM_INSTANT_DEATH = 0x20000000u32,
            DBG_EM_LEVELUP_ESP = 0x100000u32,
            DBG_EM_MANY_DAMAGE = 0x4000000u32,
            DBG_EM_NO_ATTACK = 0x1000000u32,
            DBG_EM_NO_CHANGE_REACTION = 0x40000u32,
            DBG_EM_NO_DAMAGE = 0x80000000u32,
            DBG_EM_NO_STUN = 0x2000000u32,
            DBG_EM_SELECT = 0x10000000u32,
            DBG_EM_STUN_MAX = 0x8000000u32,
            DBG_EM_TEAM = 0x200000u32,
            DBG_EM_WAIT_MODE = 0x40000000u32,
            DBG_EVENT_TEST_DRAW = 0x10u32,
            DBG_GI_TOOL = 0x40u32,
            DBG_NO_CAMERA_MOUSE = 0x200u32,
            DBG_NPC_SEDACTIVE = 0x20000u32,
            DBG_PERMIT_STEP_MODE_USE_WND = 0x1u32,
            DBG_PL_DAMAGE_TEST = 0x10000u32,
            DBG_PL_FRONT_CAPSULE_CK = 0x20u32,
            DBG_PL_WEP_LV_MAX = 0x2u32,
            DBG_SCENE_CAPTURE = 0x8u32,
            DBG_SCENE_CAPTURE_READY = 0x4u32,
            DBG_SCR_SHOT_CONSTANT = 0x2000u32,
            DBG_SCR_SHOT_DISTANTVIEW = 0x800u32,
            DBG_SCR_SHOT_ESP_LIGHT = 0x1000u32,
            DBG_SCR_SHOT_TOOL = 0x4000u32,
            DBG_STOP_TEX_READ = 0x400u32,
            DBG_TOOL_SLOW_MODE = 0x8000u32,
        });
        crate :: c_enum ! (DBG_FLAGS_BITS_3 : u32 {
            DBG_FREECAM_SCR_MODE = 0x10000000u32,
        });
        crate :: c_enum ! (DBSTP_FLAG : u32 {
            DBSTP_ALLHIT = 0x20u32,
            DBSTP_ALL_MODEL = 0x21u32,
            DBSTP_ANIM = 0x35u32,
            DBSTP_ATDMHIT = 0x10u32,
            DBSTP_CALC_ROUTE = 0x39u32,
            DBSTP_CAMERA = 0x16u32,
            DBSTP_CLOTH_CALC_OFF = 0x15u32,
            DBSTP_DEBUG_LOG = 0x32u32,
            DBSTP_EM = 0x2u32,
            DBSTP_ESP = 0x4u32,
            DBSTP_ESPCALL = 0x25u32,
            DBSTP_ETC = 0x3u32,
            DBSTP_EVENT = 0x14u32,
            DBSTP_FILTER = 0x7u32,
            DBSTP_FOOT_IK = 0x31u32,
            DBSTP_GPU_BULLET = 0x1bu32,
            DBSTP_HAP_DISP = 0x19u32,
            DBSTP_HAP_LAZY_MOUNT = 0x3bu32,
            DBSTP_HAP_SCENARIO = 0x3au32,
            DBSTP_IK = 0x1au32,
            DBSTP_KEYBORED_SHORTCUT = 0x27u32,
            DBSTP_LAYOUT_SET = 0xbu32,
            DBSTP_LIGHT = 0x17u32,
            DBSTP_MAP_UPDATE = 0x50u32,
            DBSTP_MODEL_TREE_OFF = 0x51u32,
            DBSTP_MODEL_WIND_RECEIVE = 0x30u32,
            DBSTP_OBJ = 0x0u32,
            DBSTP_OBJHIT = 0x11u32,
            DBSTP_PAD_VIB = 0xau32,
            DBSTP_PL = 0x1u32,
            DBSTP_POD_SUSPEND = 0x40u32,
            DBSTP_SCENARIO = 0x13u32,
            DBSTP_SCENE = 0x22u32,
            DBSTP_SCE_AT = 0x18u32,
            DBSTP_SCR = 0x5u32,
            DBSTP_SCRHIT = 0x12u32,
            DBSTP_SHADOW = 0x8u32,
            DBSTP_STEP_MODE = 0x38u32,
            DBSTP_SUBPL = 0x9u32,
            DBSTP_UI = 0x6u32,
            DBSTP_UPDATE_VFCUL = 0x36u32,
            DBSTP_WND_WINDOW_SYSTEM = 0x34u32,
        });
        crate :: c_enum ! (DBSTP_FLAGS_BITS_0 : u32 {
            DBSTP_ATDMHIT = 0x8000u32,
            DBSTP_CAMERA = 0x200u32,
            DBSTP_CLOTH_CALC_OFF = 0x400u32,
            DBSTP_EM = 0x20000000u32,
            DBSTP_ESP = 0x8000000u32,
            DBSTP_ETC = 0x10000000u32,
            DBSTP_EVENT = 0x800u32,
            DBSTP_FILTER = 0x1000000u32,
            DBSTP_GPU_BULLET = 0x10u32,
            DBSTP_HAP_DISP = 0x40u32,
            DBSTP_IK = 0x20u32,
            DBSTP_LAYOUT_SET = 0x100000u32,
            DBSTP_LIGHT = 0x100u32,
            DBSTP_OBJ = 0x80000000u32,
            DBSTP_OBJHIT = 0x4000u32,
            DBSTP_PAD_VIB = 0x200000u32,
            DBSTP_PL = 0x40000000u32,
            DBSTP_SCENARIO = 0x1000u32,
            DBSTP_SCE_AT = 0x80u32,
            DBSTP_SCR = 0x4000000u32,
            DBSTP_SCRHIT = 0x2000u32,
            DBSTP_SHADOW = 0x800000u32,
            DBSTP_SUBPL = 0x400000u32,
            DBSTP_UI = 0x2000000u32,
        });
        crate :: c_enum ! (DBSTP_FLAGS_BITS_1 : u32 {
            DBSTP_ALLHIT = 0x80000000u32,
            DBSTP_ALL_MODEL = 0x40000000u32,
            DBSTP_ANIM = 0x400u32,
            DBSTP_CALC_ROUTE = 0x40u32,
            DBSTP_DEBUG_LOG = 0x2000u32,
            DBSTP_ESPCALL = 0x4000000u32,
            DBSTP_FOOT_IK = 0x4000u32,
            DBSTP_HAP_LAZY_MOUNT = 0x10u32,
            DBSTP_HAP_SCENARIO = 0x20u32,
            DBSTP_KEYBORED_SHORTCUT = 0x1000000u32,
            DBSTP_MODEL_WIND_RECEIVE = 0x8000u32,
            DBSTP_SCENE = 0x20000000u32,
            DBSTP_STEP_MODE = 0x80u32,
            DBSTP_UPDATE_VFCUL = 0x200u32,
            DBSTP_WND_WINDOW_SYSTEM = 0x800u32,
        });
        crate :: c_enum ! (DBSTP_FLAGS_BITS_2 : u32 {
            DBSTP_MAP_UPDATE = 0x8000u32,
            DBSTP_MODEL_TREE_OFF = 0x4000u32,
            DBSTP_POD_SUSPEND = 0x80000000u32,
        });
        crate :: c_enum ! (DISP_FLAG : u32 {
            DISP_NO_BAOBJ = 0xdu32,
            DISP_NO_BHOBJ = 0xeu32,
            DISP_NO_BMOBJ = 0xcu32,
            DISP_NO_EM = 0x2u32,
            DISP_NO_ESP = 0x4u32,
            DISP_NO_ETCOBJ = 0x3u32,
            DISP_NO_MOVIE = 0x6u32,
            DISP_NO_OBJ = 0x0u32,
            DISP_NO_PL = 0x1u32,
            DISP_NO_SCR = 0x5u32,
            DISP_NO_SEAMLESS_MAP = 0x7u32,
            DISP_NO_WP = 0xbu32,
        });
        crate :: c_enum ! (DISP_FLAGS_BITS_0 : u32 {
            DISP_NO_BAOBJ = 0x40000u32,
            DISP_NO_BHOBJ = 0x20000u32,
            DISP_NO_BMOBJ = 0x80000u32,
            DISP_NO_EM = 0x20000000u32,
            DISP_NO_ESP = 0x8000000u32,
            DISP_NO_ETCOBJ = 0x10000000u32,
            DISP_NO_MOVIE = 0x2000000u32,
            DISP_NO_OBJ = 0x80000000u32,
            DISP_NO_PL = 0x40000000u32,
            DISP_NO_SCR = 0x4000000u32,
            DISP_NO_SEAMLESS_MAP = 0x1000000u32,
            DISP_NO_WP = 0x100000u32,
        });
        crate :: c_enum ! (GAME_FLAG : u32 {
            GAME_2B_BRINK = 0x15u32,
            GAME_ADAM_QUBE_MOVE = 0x23u32,
            GAME_ADAM_QUBE_STOP = 0x21u32,
            GAME_CAMERA_RL_REVERSE = 0x1u32,
            GAME_CAMERA_UD_REVERSE = 0x0u32,
            GAME_CYBERSPACE_ATK_START = 0x1eu32,
            GAME_CYBERSPACE_ATK_STOP = 0x1cu32,
            GAME_CYBERSPACE_STOP = 0x1bu32,
            GAME_DLC_UNMOUNT = 0x25u32,
            GAME_DLC_UNMOUNT_WAIT = 0x26u32,
            GAME_FREE_FLIGHT = 0x16u32,
            GAME_FRIENDLY_FIRE_DISABLE = 0x1du32,
            GAME_HACKING = 0x11u32,
            GAME_HACKING_HUMANOID = 0x1au32,
            GAME_LOADING_HACKING = 0x20u32,
            GAME_LOADING_LONG = 0x19u32,
            GAME_LOADING_SHORT = 0x1fu32,
            GAME_NPC_PASCAL = 0x17u32,
            GAME_PLAYER_2BA2 = 0x6u32,
            GAME_PLAYER_9S = 0x12u32,
            GAME_PLAYER_9SA2 = 0x7u32,
            GAME_PLAYER_A2 = 0x13u32,
            GAME_PLAYER_FUNNEL = 0x10u32,
            GAME_PLAYER_PASCAL = 0x14u32,
            GAME_PL_WALK_TALK_ONLY = 0x18u32,
            GAME_SAVE_BAN = 0x24u32,
            GAME_STAFFROLL = 0x22u32,
            GAME_STOP_PL_ATK_L = 0x9u32,
            GAME_STOP_PL_ATK_S = 0x8u32,
            GAME_STOP_PL_ESCAPE = 0xeu32,
            GAME_STOP_PL_GUN = 0xbu32,
            GAME_STOP_PL_JUMP = 0xau32,
            GAME_STOP_PL_MOVE = 0xfu32,
            GAME_STOP_PL_SKILL_A = 0xcu32,
            GAME_STOP_PL_SKILL_B = 0xdu32,
        });
        crate :: c_enum ! (GAME_FLAGS_BITS_0 : u32 {
            GAME_ADAM_QUBE_MOVE = 0x10000000u32,
            GAME_ADAM_QUBE_STOP = 0x40000000u32,
            GAME_DLC_UNMOUNT = 0x4000000u32,
            GAME_DLC_UNMOUNT_WAIT = 0x2000000u32,
            GAME_LOADING_HACKING = 0x80000000u32,
            GAME_SAVE_BAN = 0x8000000u32,
            GAME_STAFFROLL = 0x20000000u32,
        });
        crate :: c_enum ! (GAME_FLAGS_BITS_1 : u32 {
            GAME_2B_BRINK = 0x400u32,
            GAME_CAMERA_RL_REVERSE = 0x40000000u32,
            GAME_CAMERA_UD_REVERSE = 0x80000000u32,
            GAME_CYBERSPACE_ATK_START = 0x2u32,
            GAME_CYBERSPACE_ATK_STOP = 0x8u32,
            GAME_CYBERSPACE_STOP = 0x10u32,
            GAME_FREE_FLIGHT = 0x200u32,
            GAME_FRIENDLY_FIRE_DISABLE = 0x4u32,
            GAME_HACKING = 0x4000u32,
            GAME_HACKING_HUMANOID = 0x20u32,
            GAME_LOADING_LONG = 0x40u32,
            GAME_LOADING_SHORT = 0x1u32,
            GAME_NPC_PASCAL = 0x100u32,
            GAME_PLAYER_2BA2 = 0x2000000u32,
            GAME_PLAYER_9S = 0x2000u32,
            GAME_PLAYER_9SA2 = 0x1000000u32,
            GAME_PLAYER_A2 = 0x1000u32,
            GAME_PLAYER_FUNNEL = 0x8000u32,
            GAME_PLAYER_PASCAL = 0x800u32,
            GAME_PL_WALK_TALK_ONLY = 0x80u32,
            GAME_STOP_PL_ATK_L = 0x400000u32,
            GAME_STOP_PL_ATK_S = 0x800000u32,
            GAME_STOP_PL_ESCAPE = 0x20000u32,
            GAME_STOP_PL_GUN = 0x100000u32,
            GAME_STOP_PL_JUMP = 0x200000u32,
            GAME_STOP_PL_MOVE = 0x10000u32,
            GAME_STOP_PL_SKILL_A = 0x80000u32,
            GAME_STOP_PL_SKILL_B = 0x40000u32,
        });
        crate :: c_enum ! (GRAPHIC_FLAG : u32 {
            GRAPHIC_BLUR_OFF_GAME = 0xdu32,
            GRAPHIC_BLUR_OFF_SYSTEM = 0xcu32,
            GRAPHIC_CAM_AUTO_FOCUS = 0x26u32,
            GRAPHIC_COMPUTE_ASYNC = 0x5eu32,
            GRAPHIC_COMPUTE_PARTICLE_COLLISION = 0x52u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_BITONICSORT = 0x54u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_DRAW = 0x51u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_FIXEDSORT = 0x55u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_UPDATE = 0x50u32,
            GRAPHIC_COMPUTE_PARTICLE_RADIXSORT = 0x56u32,
            GRAPHIC_COMPUTE_PARTICLE_VECTORFIELD = 0x53u32,
            GRAPHIC_COMP_CLEAR_BUFF = 0x30u32,
            GRAPHIC_COMP_CLEAR_GBUFFER = 0x35u32,
            GRAPHIC_COMP_CUBE_UPDATE = 0x22u32,
            GRAPHIC_CRAA_ON = 0x29u32,
            GRAPHIC_DEFERRED = 0x2u32,
            GRAPHIC_DRAW_MOVIE = 0x40u32,
            GRAPHIC_DRAW_PREVFRAME = 0x33u32,
            GRAPHIC_FOWARD_ON = 0x28u32,
            GRAPHIC_FXAA_ON = 0x2au32,
            GRAPHIC_MIP_MAX_ON = 0x14u32,
            GRAPHIC_MIRROR_DRAW = 0x2du32,
            GRAPHIC_NOUSE_FILTER_GRADATION = 0x13u32,
            GRAPHIC_NOUSE_REALTIME_TONEMAP = 0x12u32,
            GRAPHIC_NO_CAM_ALPHA = 0x23u32,
            GRAPHIC_NO_DOF = 0x9u32,
            GRAPHIC_NO_SHW_CAST_CULL = 0x21u32,
            GRAPHIC_PREFOGCOLOR_UPDATE = 0x24u32,
            GRAPHIC_RAIN_MODE = 0x2fu32,
            GRAPHIC_RESOLVE_PREEFFTEXTURE = 0x36u32,
            GRAPHIC_SET_UI_RESOLVE_PREVFRAME = 0x31u32,
            GRAPHIC_SHADER_INIT_OVER = 0x25u32,
            GRAPHIC_SHADOWCAST_ENTRY_CHECK = 0x16u32,
            GRAPHIC_SHADOW_OFF = 0x2eu32,
            GRAPHIC_SLOW_FILTER_ENEMY = 0x11u32,
            GRAPHIC_SLOW_FILTER_PLAYER = 0x10u32,
            GRAPHIC_SMAA_ON = 0x2bu32,
            GRAPHIC_SSAO_ON = 0x2cu32,
            GRAPHIC_SSAO_VER2 = 0x27u32,
            GRAPHIC_SSSSS_MODE = 0x15u32,
            GRAPHIC_STOP_3D_DRAW = 0xfu32,
            GRAPHIC_STOP_RESOLVE_PREVFRAME = 0x32u32,
            GRAPHIC_STP_CAM_VFCUL = 0x20u32,
            GRAPHIC_UI_GAME_CAPTER = 0x34u32,
        });
        crate :: c_enum ! (GRAPHIC_FLAGS_BITS_0 : u32 {
            GRAPHIC_BLUR_OFF_GAME = 0x40000u32,
            GRAPHIC_BLUR_OFF_SYSTEM = 0x80000u32,
            GRAPHIC_DEFERRED = 0x20000000u32,
            GRAPHIC_MIP_MAX_ON = 0x800u32,
            GRAPHIC_NOUSE_FILTER_GRADATION = 0x1000u32,
            GRAPHIC_NOUSE_REALTIME_TONEMAP = 0x2000u32,
            GRAPHIC_NO_DOF = 0x400000u32,
            GRAPHIC_SHADOWCAST_ENTRY_CHECK = 0x200u32,
            GRAPHIC_SLOW_FILTER_ENEMY = 0x4000u32,
            GRAPHIC_SLOW_FILTER_PLAYER = 0x8000u32,
            GRAPHIC_SSSSS_MODE = 0x400u32,
            GRAPHIC_STOP_3D_DRAW = 0x10000u32,
        });
        crate :: c_enum ! (GRAPHIC_FLAGS_BITS_1 : u32 {
            GRAPHIC_CAM_AUTO_FOCUS = 0x2000000u32,
            GRAPHIC_COMP_CLEAR_BUFF = 0x8000u32,
            GRAPHIC_COMP_CLEAR_GBUFFER = 0x400u32,
            GRAPHIC_COMP_CUBE_UPDATE = 0x20000000u32,
            GRAPHIC_CRAA_ON = 0x400000u32,
            GRAPHIC_DRAW_PREVFRAME = 0x1000u32,
            GRAPHIC_FOWARD_ON = 0x800000u32,
            GRAPHIC_FXAA_ON = 0x200000u32,
            GRAPHIC_MIRROR_DRAW = 0x40000u32,
            GRAPHIC_NO_CAM_ALPHA = 0x10000000u32,
            GRAPHIC_NO_SHW_CAST_CULL = 0x40000000u32,
            GRAPHIC_PREFOGCOLOR_UPDATE = 0x8000000u32,
            GRAPHIC_RAIN_MODE = 0x10000u32,
            GRAPHIC_RESOLVE_PREEFFTEXTURE = 0x200u32,
            GRAPHIC_SET_UI_RESOLVE_PREVFRAME = 0x4000u32,
            GRAPHIC_SHADER_INIT_OVER = 0x4000000u32,
            GRAPHIC_SHADOW_OFF = 0x20000u32,
            GRAPHIC_SMAA_ON = 0x100000u32,
            GRAPHIC_SSAO_ON = 0x80000u32,
            GRAPHIC_SSAO_VER2 = 0x1000000u32,
            GRAPHIC_STOP_RESOLVE_PREVFRAME = 0x2000u32,
            GRAPHIC_STP_CAM_VFCUL = 0x80000000u32,
            GRAPHIC_UI_GAME_CAPTER = 0x800u32,
        });
        crate :: c_enum ! (GRAPHIC_FLAGS_BITS_2 : u32 {
            GRAPHIC_COMPUTE_ASYNC = 0x2u32,
            GRAPHIC_COMPUTE_PARTICLE_COLLISION = 0x2000u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_BITONICSORT = 0x800u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_DRAW = 0x4000u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_FIXEDSORT = 0x400u32,
            GRAPHIC_COMPUTE_PARTICLE_NO_UPDATE = 0x8000u32,
            GRAPHIC_COMPUTE_PARTICLE_RADIXSORT = 0x200u32,
            GRAPHIC_COMPUTE_PARTICLE_VECTORFIELD = 0x1000u32,
            GRAPHIC_DRAW_MOVIE = 0x80000000u32,
        });
        crate :: c_enum ! (GRAPHIC_FLAGS_BITS_3 : u32 {
            UNKN_1 = 0x0u32,
            UNKN_2 = 0x1u32,
        });
        crate :: c_enum ! (STA_FLAG : u32 {
            STA_ACCESS_OBJ = 0x3eu32,
            STA_ACDB_BAN = 0x2bu32,
            STA_BUNKER = 0x9u32,
            STA_BUNKER_ELEV = 0x3bu32,
            STA_CAMERA_LEAVE_PLAYER = 0x1du32,
            STA_CAPTION = 0x12u32,
            STA_CIWS = 0x3au32,
            STA_CONTINUE = 0x6u32,
            STA_CREDIT_NO_PLAYABLE = 0x7u32,
            STA_DATA_DEL_EVENT = 0x36u32,
            STA_DIALOG_PAUSE = 0x1bu32,
            STA_ELEV = 0x28u32,
            STA_EM_NO_ITEM_DORP = 0x33u32,
            STA_EM_WAIT = 0x37u32,
            STA_ENDROLL_SHOOTING = 0x1eu32,
            STA_ENEMYSET_ROOM = 0x23u32,
            STA_EVENT = 0x1u32,
            STA_EVENT_2MOVE = 0x3u32,
            STA_EVENT_2MOVE_DRAW_SKIP_FRAME = 0x4u32,
            STA_EVENT_CAMERA_LINK = 0xcu32,
            STA_EVENT_WINDOW_TALK = 0x3du32,
            STA_FAST_TRAVEL = 0x18u32,
            STA_FLAG_DBG_MODE = 0x19u32,
            STA_GALLERY = 0x11u32,
            STA_GAMECENTER = 0x32u32,
            STA_HACKING_TRANSITION = 0x10u32,
            STA_HAP_AUTO = 0x34u32,
            STA_HAP_AUTO_HIGH = 0x35u32,
            STA_HAP_FADEOUT = 0x2au32,
            STA_KAIJU_STG = 0x3fu32,
            STA_LOCAL_AREA_INVALID = 0x16u32,
            STA_MOUSE_CURSOR_ON = 0x26u32,
            STA_MOVIE = 0x1fu32,
            STA_MT_BEHEVIOR = 0x8u32,
            STA_NOVEL = 0x1au32,
            STA_NOVEL_PLAY = 0x29u32,
            STA_P200_110_ADAM_NET_OFF = 0x17u32,
            STA_PAUSE = 0x0u32,
            STA_PAUSE_CAPTURE = 0x15u32,
            STA_PAUSE_IMAGE_VIEW = 0x1cu32,
            STA_PAUSE_SKIPCHECK_ONLY = 0x25u32,
            STA_PAUSE_TUTORIAL = 0x21u32,
            STA_PICTUREBOOK_PLAY = 0x24u32,
            STA_PL_NO_DAMAGE = 0x3cu32,
            STA_QTE = 0xau32,
            STA_SAVE_BAN = 0x27u32,
            STA_SCRIPT_EVENT_MODE = 0xbu32,
            STA_SEARCH_MODE = 0x30u32,
            STA_SHOOTING = 0x13u32,
            STA_SHORTCUT_ITEM = 0x22u32,
            STA_SOFT_EVENT = 0x2u32,
            STA_SUBSCREEN_DRAW_MODEL = 0x14u32,
            STA_SUSPEND = 0x5u32,
            STA_THREAD_MOVE = 0x20u32,
            STA_UI_BUG = 0x31u32,
        });
        crate :: c_enum ! (STA_FLAGS_BITS_0 : u32 {
            STA_BUNKER = 0x400000u32,
            STA_CAMERA_LEAVE_PLAYER = 0x4u32,
            STA_CAPTION = 0x2000u32,
            STA_CONTINUE = 0x2000000u32,
            STA_CREDIT_NO_PLAYABLE = 0x1000000u32,
            STA_DIALOG_PAUSE = 0x10u32,
            STA_ENDROLL_SHOOTING = 0x2u32,
            STA_EVENT = 0x40000000u32,
            STA_EVENT_2MOVE = 0x10000000u32,
            STA_EVENT_2MOVE_DRAW_SKIP_FRAME = 0x8000000u32,
            STA_EVENT_CAMERA_LINK = 0x80000u32,
            STA_FAST_TRAVEL = 0x80u32,
            STA_FLAG_DBG_MODE = 0x40u32,
            STA_GALLERY = 0x4000u32,
            STA_HACKING_TRANSITION = 0x8000u32,
            STA_LOCAL_AREA_INVALID = 0x200u32,
            STA_MOVIE = 0x1u32,
            STA_MT_BEHEVIOR = 0x800000u32,
            STA_NOVEL = 0x20u32,
            STA_P200_110_ADAM_NET_OFF = 0x100u32,
            STA_PAUSE = 0x80000000u32,
            STA_PAUSE_CAPTURE = 0x400u32,
            STA_PAUSE_IMAGE_VIEW = 0x8u32,
            STA_QTE = 0x200000u32,
            STA_SCRIPT_EVENT_MODE = 0x100000u32,
            STA_SHOOTING = 0x1000u32,
            STA_SOFT_EVENT = 0x20000000u32,
            STA_SUBSCREEN_DRAW_MODEL = 0x800u32,
            STA_SUSPEND = 0x4000000u32,
        });
        crate :: c_enum ! (STA_FLAGS_BITS_1 : u32 {
            STA_ACCESS_OBJ = 0x2u32,
            STA_ACDB_BAN = 0x100000u32,
            STA_BUNKER_ELEV = 0x10u32,
            STA_CIWS = 0x20u32,
            STA_DATA_DEL_EVENT = 0x200u32,
            STA_ELEV = 0x800000u32,
            STA_EM_NO_ITEM_DORP = 0x1000u32,
            STA_EM_WAIT = 0x100u32,
            STA_ENEMYSET_ROOM = 0x10000000u32,
            STA_EVENT_WINDOW_TALK = 0x4u32,
            STA_GAMECENTER = 0x2000u32,
            STA_HAP_AUTO = 0x800u32,
            STA_HAP_AUTO_HIGH = 0x400u32,
            STA_HAP_FADEOUT = 0x200000u32,
            STA_KAIJU_STG = 0x1u32,
            STA_MOUSE_CURSOR_ON = 0x2000000u32,
            STA_NOVEL_PLAY = 0x400000u32,
            STA_PAUSE_SKIPCHECK_ONLY = 0x4000000u32,
            STA_PAUSE_TUTORIAL = 0x40000000u32,
            STA_PICTUREBOOK_PLAY = 0x8000000u32,
            STA_PL_NO_DAMAGE = 0x8u32,
            STA_SAVE_BAN = 0x1000000u32,
            STA_SEARCH_MODE = 0x8000u32,
            STA_SHORTCUT_ITEM = 0x20000000u32,
            STA_THREAD_MOVE = 0x80000000u32,
            STA_UI_BUG = 0x4000u32,
        });
        crate :: c_enum ! (STOP_FLAG : u32 {
            STP_EM = 0x2u32,
            STP_EM_ATK = 0x13u32,
            STP_ESP = 0x4u32,
            STP_ESP_COMPUTE_UPADTE = 0x30u32,
            STP_ESP_LINECHECK = 0x31u32,
            STP_ETCOBJ = 0x3u32,
            STP_EVENT_SKIP = 0x10u32,
            STP_FILTER = 0x7u32,
            STP_GAME_UPDATE = 0x12u32,
            STP_HAP_PL_KEY = 0x22u32,
            STP_IK = 0xdu32,
            STP_KEYBOARD_PAD = 0x20u32,
            STP_MOUSE_RESTRICTION = 0x21u32,
            STP_OBJ = 0x0u32,
            STP_PL = 0x1u32,
            STP_PL_ATTACK_KEY = 0xcu32,
            STP_PL_CAM_KEY = 0xeu32,
            STP_PL_KEY = 0xau32,
            STP_PL_MOVE_KEY = 0xbu32,
            STP_PL_NO_FACE_MOVE = 0x14u32,
            STP_SCENARIO = 0x11u32,
            STP_SCR = 0x5u32,
            STP_SHADOW = 0x8u32,
            STP_SUBPL = 0x9u32,
            STP_TRIGGER = 0xfu32,
            STP_UI = 0x6u32,
        });
        crate :: c_enum ! (STOP_FLAGS_BITS_0 : u32 {
            STP_EM = 0x20000000u32,
            STP_EM_ATK = 0x1000u32,
            STP_ESP = 0x8000000u32,
            STP_ETCOBJ = 0x10000000u32,
            STP_EVENT_SKIP = 0x8000u32,
            STP_FILTER = 0x1000000u32,
            STP_GAME_UPDATE = 0x2000u32,
            STP_IK = 0x40000u32,
            STP_OBJ = 0x80000000u32,
            STP_PL = 0x40000000u32,
            STP_PL_ATTACK_KEY = 0x80000u32,
            STP_PL_CAM_KEY = 0x20000u32,
            STP_PL_KEY = 0x200000u32,
            STP_PL_MOVE_KEY = 0x100000u32,
            STP_PL_NO_FACE_MOVE = 0x800u32,
            STP_SCENARIO = 0x4000u32,
            STP_SCR = 0x4000000u32,
            STP_SHADOW = 0x800000u32,
            STP_SUBPL = 0x400000u32,
            STP_TRIGGER = 0x10000u32,
            STP_UI = 0x2000000u32,
        });
        crate :: c_enum ! (STOP_FLAGS_BITS_1 : u32 {
            STP_ESP_COMPUTE_UPADTE = 0x8000u32,
            STP_ESP_LINECHECK = 0x4000u32,
            STP_HAP_PL_KEY = 0x20000000u32,
            STP_KEYBOARD_PAD = 0x80000000u32,
            STP_MOUSE_RESTRICTION = 0x40000000u32,
        });
        crate :: c_enum ! (STOP_FLAGS_BITS_3 : u32 {
            UNKN_1 = 0x0u32,
            UNKN_2 = 0x1u32,
        });
    }
    pub mod tr {
        crate :: c_enum ! (BinaryArchiveFlags : u8 {
            LittleEndian = 0x1u8,
            Sectioned = 0x2u8,
            ShortSectionSize = 0x4u8,
            Utf8Strings = 0x8u8,
        });
    }
    crate :: c_enum ! (TypeId : u32 {
        Bool = 0x1u32,
        Char = 0x2u32,
        Double = 0xcu32,
        Float = 0xbu32,
        Int = 0x7u32,
        LayoutObj = 0x134u32,
        LongLong = 0x9u32,
        Short = 0x5u32,
        SignedChar = 0x3u32,
        UnsignedChar = 0x4u32,
        UnsignedInt = 0x8u32,
        UnsignedLongLong = 0xau32,
        UnsignedShort = 0x6u32,
        app_EntityLayout = 0x3fu32,
        hap_Action = 0x3cu32,
        hap_GroupImpl = 0x3au32,
        hap_Hap = 0x3bu32,
        hap_SceneEntities = 0xbeu32,
        hap_StateObject = 0xbfu32,
    });
}
pub mod Animation {
    pub mod Motion {
        crate :: c_enum ! (EffectSeqSource : u8 {
            ObjectEffect = 0x0u8,
            ResidentEffect = 0x1u8,
            RoomEffect = 0x2u8,
            Self_ = 0x3u8,
        });
        crate :: c_enum ! (LoadedMotFileFlag20 : u32 {
            MirrorX = 0x1u32,
        });
        #[allow(non_upper_case_globals)]
        impl LoadedMotFileFlag20 {
            #[deprecated(note = "renamed to MirrorX")]
            pub const MIRROW_X: Self = Self::MirrorX;
        }
        crate :: c_enum ! (MotionFadeState : u32 {
            FadeInHeld = 0x1u32,
            FadeOutHeld = 0x4u32,
            FadedOut = 0x6u32,
            FadingIn = 0x2u32,
            FadingOut = 0x5u32,
            Full = 0x3u32,
            None = 0x0u32,
        });
        crate :: c_enum ! (MotionMixList : u32 {
            Additive = 0x2u32,
            Normal = 0x0u32,
            Overlay = 0x1u32,
        });
        crate :: c_enum ! (MotionNodeFlags : u32 {
            Additive = 0x10u32,
            CarryEspPilot = 0x800u32,
            Flag400000 = 0x400000u32,
            IgnoreTimeScale = 0x800000u32,
            KeepAfterFinish = 0x200u32,
            KeyedChannelsOnly = 0x80000u32,
            Mirror = 0x40u32,
            NoRootMotion = 0x80u32,
            NoSeqFile = 0x400u32,
            None = 0x0u32,
            Once = 0x8000000u32,
            Overlay = 0x40000u32,
            RootIgnoreScale = 0x200000u32,
            RootKeepXZRotation = 0x1000000u32,
            RootLoopWrap = 0x4000u32,
            RootMotionSource = 0x100u32,
            RootXUnweighted = 0x8000u32,
            RootYUnweighted = 0x10000u32,
            RootZUnweighted = 0x20000u32,
            SeqOnlyHeaviestChild = 0x2000u32,
            SeqTracksMuted = 0x1000u32,
            ShareSeqSpeed = 0x2000000u32,
            StopOnSlot0Play = 0x20u32,
            WholeFrames = 0x100000u32,
        });
        #[allow(non_upper_case_globals)]
        impl MotionNodeFlags {
            #[deprecated(note = "renamed to Mirror")]
            pub const BoneRemap: Self = Self::Mirror;
        }
        crate :: c_enum ! (MotionProgressFlags : u32 {
            Finished = 0x40u32,
            Jump = 0x4u32,
            Jumped = 0x8u32,
            None = 0x0u32,
            Start = 0x1u32,
            Started = 0x2u32,
            Sweep = 0x10u32,
            Swept = 0x20u32,
        });
        crate :: c_enum ! (MotionSamplerFlags : u32 {
            Bound = 0x1u32,
            ExcludeBones = 0x4u32,
            Sampled = 0x2u32,
        });
        crate :: c_enum ! (SeqEffectFlags : u16 {
            NO_DISPLACEMENT = 0x2u16,
            ONCE = 0x1u16,
            ON_CLIP_STOP = 0x8000u16,
        });
        crate :: c_enum ! (SeqMeshAct : u8 {
            Hide = 0x2u8,
            None = 0x0u8,
            Show = 0x1u8,
        });
        crate :: c_enum ! (SeqTrackMask : u32 {
            Attack = 0x10u32,
            Effect = 0x1u32,
            Flags = 0x4u32,
            Mesh = 0x40u32,
            None = 0x0u32,
            Se = 0x2u32,
            Speed = 0x8u32,
            Vib = 0x20u32,
        });
    }
    crate :: c_enum ! (AnimationManagerPlaybackFlags : u32 {
        NoRootMotion = 0x1u32,
        None = 0x0u32,
        PoseOnlyWhenVisible = 0x4u32,
        WholeFrames = 0x2u32,
    });
    crate :: c_enum ! (AnimationManagerUpdateFlags : u32 {
        AdvanceFixedRate = 0x10u32,
        AdvanceWithEntityTime = 0x2u32,
        ApplyExp = 0x4u32,
        ApplySop = 0x8u32,
        SourceBound = 0x1u32,
    });
    crate :: c_enum ! (ExpChannel : u8 {
        RotateX = 0x3u8,
        RotateY = 0x4u8,
        RotateZ = 0x5u8,
        ScaleX = 0x7u8,
        ScaleY = 0x8u8,
        ScaleZ = 0x9u8,
        TranslateX = 0x0u8,
        TranslateY = 0x1u8,
        TranslateZ = 0x2u8,
    });
    crate :: c_enum ! (ExpFunction : u16 {
        Abs = 0x1u16,
        Ceil = 0x2u16,
        Floor = 0x3u16,
        Fmod = 0x4u16,
        IfElse = 0x0u16,
    });
    crate :: c_enum ! (ExpOperator : u16 {
        Add = 0x0u16,
        And = 0x6u16,
        Div = 0x3u16,
        Greater = 0x5u16,
        Less = 0x4u16,
        Mul = 0x2u16,
        Or = 0x7u16,
        Sub = 0x1u16,
    });
    crate :: c_enum ! (ExpTokenType : u8 {
        BoneChannel = 0x3u8,
        CloseParen = 0x2u8,
        Constant = 0x4u8,
        Curve = 0x8u8,
        End = 0x0u8,
        Function = 0x6u8,
        OpenParen = 0x1u8,
        Operator = 0x5u8,
    });
    crate :: c_enum ! (RootMotionMode : u32 {
        Absolute = 0x3u32,
        AbsoluteWithScale = 0x2u32,
        ComputeOnly = 0x4u32,
        Delta = 0x0u32,
        PoseDelta = 0x1u32,
    });
    crate :: c_enum ! (SopName : u32 {
        AxisAngle0 = 0xf0c45656u32,
        AxisAngle1 = 0x87c366c0u32,
        AxisAngle2 = 0x1eca377au32,
        AxisMove = 0xa0530081u32,
        AxisRoll = 0x61d80537u32,
        AxisRollBlend = 0xb1fff4e6u32,
        CopyRotate = 0x419a6851u32,
        InputObject = 0x1b5b0525u32,
        MoveAngle0 = 0x83cc1313u32,
        MoveAngle1 = 0xf4cb2385u32,
        MoveLength = 0xfb66b61u32,
        MoveOffset = 0x57c13f03u32,
        MoveRange0 = 0xf583549cu32,
        MoveRange1 = 0x8284640au32,
        OutputObject = 0x5b0292ddu32,
        PitchLimit0 = 0x7ac1f875u32,
        PitchLimit1 = 0xdc6c8e3u32,
        PitchRate = 0x3a601413u32,
        RollRate = 0x72b10da8u32,
        RollRate0 = 0x2ca445f6u32,
        RollRate1 = 0x5ba37560u32,
        RotateRate = 0x479150bcu32,
        UnnamedParam_64de2725 = 0x64de2725u32,
        YawLimit0 = 0x20e2107u32,
        YawLimit1 = 0x75091191u32,
        YawPitchRotate = 0x448815beu32,
        YawRate = 0xfde1dc21u32,
    });
}
pub mod Managers {
    pub mod Parsing {
        pub mod Xml {
            pub mod PrimAtData {
                crate :: c_enum ! (EPrimAtDataType : u8 {
                    PrimAtCylinder = 0x1u8,
                    PrimAtCylinderHigh = 0x4u8,
                    PrimAtHexahedron = 0x2u8,
                    PrimAtHexahedron8Point = 0x10u8,
                    PrimAtHexahedronHigh = 0x5u8,
                    PrimAtPointList = 0x3u8,
                    PrimAtPolygonHigh = 0x11u8,
                    PrimAtSphere = 0x0u8,
                });
                crate :: c_enum ! (PrimAtType : u32 {
                    CYLINDER = 0x1u32,
                    CYLINDER_HIGH = 0x4u32,
                    HEXAHEDRON = 0x2u32,
                    HEXAHEDRON_8POINT = 0x10u32,
                    HEXAHEDRON_HIGH = 0x5u32,
                    POINT_LIST = 0x3u32,
                    POLYGON_HIGH = 0x11u32,
                    SPHERE = 0x0u32,
                });
            }
        }
        pub mod Binary {
            crate :: c_enum ! (EstPropertyType : u32 {
                EMFW = 0xeu32,
                EMFWP = 0xdu32,
                EMIF0 = 0x2u32,
                EMMV = 0x9u32,
                EMPA = 0xbu32,
                EMRA = 0xcu32,
                EMSA = 0xau32,
                FVWKP = 0x7u32,
                FWK = 0x8u32,
                MJCM = 0x19u32,
                MJCMP = 0x14u32,
                MJDTP = 0x17u32,
                MJFN_ = 0x18u32,
                MJMMP = 0x16u32,
                MJNMP = 0x15u32,
                MJSG = 0x13u32,
                MJVA0 = 0x1au32,
                MOVE = 0x1u32,
                PART = 0x0u32,
                PSSA = 0x5u32,
                REND0 = 0x12u32,
                RTSA = 0x6u32,
                SZSA = 0x4u32,
                TEX = 0x3u32,
                TSC_P = 0xfu32,
                TSM_P = 0x10u32,
                TSN_P = 0x11u32,
            });
        }
    }
    crate :: c_enum ! (PauseManagerState : u32 {
        STATE_CORPSE_RETRIEVAL = 0x7u32,
        STATE_DISABLED = 0x0u32,
        STATE_EQUIP_OPTIONS = 0x5u32,
        STATE_FADE_OUT = 0x6u32,
        STATE_ON = 0x1u32,
        STATE_OPEN_MENU = 0x2u32,
        STATE_PAUSE = 0x4u32,
        STATE_SYSTEM_INTERFERENCE = 0x3u32,
        STATE_TO_START_SCREEN = 0x9u32,
    });
}
pub mod Effect {
    crate :: c_enum ! (EffectContainerKind : u32 {
        EVENT = 0x5u32,
        GLOBAL = 0x1u32,
        MAP = 0x6u32,
        NONE = 0x0u32,
        OBJECT = 0x2u32,
        PHASE = 0x3u32,
        ROOM = 0x4u32,
    });
    #[allow(non_upper_case_globals)]
    impl EffectContainerKind {
        #[deprecated(note = "renamed to GLOBAL")]
        pub const BUILTIN: Self = Self::GLOBAL;
    }
    crate :: c_enum ! (EffectControllerFlags : u32 {
        COLOR = 0x8u32,
        DEBUG_COLOR = 0x20u32,
        NONE = 0x0u32,
        PARTS_NO = 0x2u32,
        POSITION = 0x40u32,
        SCALE = 0x10u32,
        WIDESCREEN = 0x800u32,
    });
    crate :: c_enum ! (EffectControllerKind : u32 {
        DEBUG = 0x3u32,
        EVENT = 0x5u32,
        HIT_STRIP = 0x4u32,
        NORMAL = 0x0u32,
        SHELL_POLYGON = 0x6u32,
    });
    crate :: c_enum ! (EspConditionFlags : u32 {
        DISABLE_WHILE_SHOOTING = 0x1u32,
        FOLLOW_HACKING_TRANSITION = 0x4u32,
        NONE = 0x0u32,
    });
    crate :: c_enum ! (EspEmitFlags : u32 {
        EMITTER_IGNORES_FADE = 0x20u32,
        FOLLOWS_EVENT = 0x10u32,
        NONE = 0x0u32,
    });
    crate :: c_enum ! (EspManagerType : u32 {
        ACTIVE = 0x0u32,
        GAME = 0x1u32,
        GLOBAL = 0x2u32,
        HACKING = 0x3u32,
        SUBSCRMODEL = 0x4u32,
    });
    crate :: c_enum ! (EspPartFlags0 : u32 {
        BILLBOARD_Y = 0x20u32,
        FLIP_H = 0x80000u32,
        FLIP_V = 0x40000u32,
        FOLLOW_MODEL_ROOT = 0x4000u32,
        HIDE_IN_SLOW = 0x4u32,
        MASK = 0x8000000u32,
        MASK_ANIM = 0x4000000u32,
        NONE = 0x0u32,
        NO_GLOBAL_WIND = 0x2000000u32,
        NO_SCREEN_CHECK = 0x1000000u32,
        NO_SLOW = 0x2u32,
        ORIENTED = 0x100000u32,
        OUTLIVES_CONTROLLER = 0x400000u32,
        PARTS_FROM_CALLER = 0x8000u32,
        RANDOM_FLIP_H = 0x20000u32,
        RANDOM_FLIP_V = 0x10000u32,
        SHOW_ONLY_IN_SLOW = 0x8u32,
        START_SHOW_IN_SLOW = 0x800u32,
    });
    crate :: c_enum ! (EspPartFlags1 : u32 {
        ANISOTROPIC_FILTER = 0x8000000u32,
        BILLBOARD_AXIS = 0x1u32,
        CLAMP_TEXTURES = 0x10u32,
        CULL_ENABLED = 0x80000000u32,
        CULL_REVERSED = 0x2u32,
        DETACH_ON_PARENT_DEATH = 0x400u32,
        FOG = 0x4000000u32,
        HIDE_DURING_EVENTS = 0x4000u32,
        IGNORE_PARENT_SCALE = 0x40000000u32,
        LIFE_IGNORES_SLOW = 0x1000000u32,
        NONE = 0x0u32,
        NO_DEPTH_SORT = 0x2000000u32,
        SYNC_PARENT_VISIBILITY = 0x10000u32,
        UPDATE_PARENT_SCALE = 0x20u32,
        USE_SIZE_Z = 0x40u32,
        VANISH_OFF_SCREEN = 0x8u32,
        VANISH_ON_PARENT_DEATH = 0x200u32,
    });
    crate :: c_enum ! (EspRuntimeFlags : u32 {
        COLOR_LOOP_RESET = 0x4000000u32,
        NONE = 0x0u32,
        NO_COLOR_UPDATE = 0x8000000u32,
        NO_MOTION_STEP = 0x1000000u32,
        NO_SCREEN_CHECK = 0x400000u32,
        NO_TEXTURE_ANIM = 0x20000000u32,
        PIVOT_MINUS_HALF = 0x8000u32,
        RENDER_PREPARED = 0x80000u32,
        SKIP_OT_SUBMIT = 0x10000000u32,
        SLOW_DRAW_STARTED = 0x80000000u32,
        STARTED = 0x2000000u32,
        SUB_EFFECT = 0x40u32,
    });
    crate :: c_enum ! (EspStateFlags : u32 {
        APPLY_SCALE = 0x2000000u32,
        ATTACHED = 0x1u32,
        COLOR_FADE_IN_DONE = 0x2000u32,
        EMITTER = 0x4000000u32,
        FADING_OUT = 0x4u32,
        IGNORE_SLOW = 0x800u32,
        INTEGRATE_VELOCITY = 0x1000u32,
        KILL = 0x80000000u32,
        KILLED = 0x8000000u32,
        NONE = 0x0u32,
        NO_CAMERA_FADE = 0x80u32,
        NO_GRAVITY = 0x10u32,
        NO_RGB_DECAY = 0x200u32,
        NO_TICK = 0x10000000u32,
        PARENT_HIDDEN = 0x200000u32,
        PARTS_MIRRORED = 0x100u32,
        SCREEN_SPACE = 0x40u32,
        USE_SORT_POS = 0x80000u32,
    });
    crate :: c_enum ! (TimeScaleCategoryId : u32 {
        Enemy = 0x2u32,
        Etc = 0x3u32,
        Player = 0x1u32,
        Scene = 0x0u32,
    });
}
pub mod App {
    pub mod Death {
        crate :: c_enum ! (PlayerDeathStep : u32 {
            BadEnding = 0x6u32,
            Begin = 0x1u32,
            ContinueSilent = 0x4u32,
            ContinueWithDeathScreen = 0x3u32,
            Finish = 0x8u32,
            GameOverMenu = 0x5u32,
            None = 0x0u32,
            ReturnToTitle = 0x7u32,
            SelectRoute = 0x2u32,
        });
    }
}
pub mod Fw {
    crate :: c_enum ! (CollisionChannel : u32 {
        COLLISION_CHANNEL_ALL_SOLID = 0x0u32,
        COLLISION_CHANNEL_GEOMETRY = 0x1u32,
        COLLISION_CHANNEL_LAYER_10 = 0x5u32,
        COLLISION_CHANNEL_LAYER_2 = 0x2u32,
        COLLISION_CHANNEL_LAYER_20 = 0x6u32,
        COLLISION_CHANNEL_LAYER_4 = 0x3u32,
        COLLISION_CHANNEL_LAYER_8 = 0x4u32,
        COLLISION_CHANNEL_SPECIAL = 0x7u32,
    });
    crate :: c_enum ! (CollisionObjectLayer : u32 {
        COLLISION_OBJECT_LAYER_DEFAULT = 0x4u32,
        COLLISION_OBJECT_LAYER_UM = 0x10u32,
    });
    crate :: c_enum ! (CollisionShapeType : u32 {
        COLLISION_SHAPE_CAPSULE = 0x1u32,
        COLLISION_SHAPE_SPHERE = 0x0u32,
        COLLISION_SHAPE_TRIANGLE_BATCHED = 0x2u32,
        COLLISION_SHAPE_TRIANGLE_FLAT = 0x3u32,
    });
    crate :: c_enum ! (MainSceneState : u32 {
        CLEANUP = 0x4u32,
        STATE_3 = 0x3u32,
        STATE_FADEOUT_AND_SUSPEND = 0x2u32,
        STATE_LOADINGSCREEN = 0x0u32,
        STATE_PLAY = 0x1u32,
    });
}
pub mod criware {
    pub mod cri_base_internal {
        crate :: c_enum ! (CRIUTF_FTYPE : u32 { });
        crate :: c_enum ! (CriUtfHeapType : u32 { });
    }
    pub mod crifs_internal {
        crate :: c_enum ! (CpkCoreMiErrorTag : u32 { });
        crate :: c_enum ! (CpkCoreStatusTag : u32 { });
        crate :: c_enum ! (CriCpkCodecTypeTag : u32 { });
        crate :: c_enum ! (CriFsBinderTypeTag : u32 { });
    }
    pub mod cri_error_h {
        crate :: c_enum ! (CriError : u32 { });
    }
    pub mod cri_file_system_h {
        crate :: c_enum ! (CriFsBinderKind : u32 { });
        crate :: c_enum ! (CriFsBinderStatus : u32 { });
        crate :: c_enum ! (CriFsDeviceIdTag : u32 { });
        crate :: c_enum ! (CriFsFileIoModeTag : u32 { });
        crate :: c_enum ! (CriFsIoError : u32 { });
    }
}
pub mod Event {
    crate :: c_enum ! (ActorSlotFlags : u32 {
        ACTOR_SLOT_ATTACHED = 0x1u32,
        ACTOR_SLOT_CULLING_OVERRIDDEN = 0x20u32,
        ACTOR_SLOT_EVENT_LOCK = 0x10u32,
        ACTOR_SLOT_IN_EVENT_MODE = 0x2u32,
        ACTOR_SLOT_NONE = 0x0u32,
        ACTOR_SLOT_PLAYING_MOT = 0x8u32,
        ACTOR_SLOT_SUSPENDED = 0x4u32,
    });
    crate :: c_enum ! (ActorSpawnMode : u32 {
        SPAWN_ATTACH_FROM_ACTOR = 0x4u32,
        SPAWN_CREATE_NEW = 0x0u32,
        SPAWN_REUSE_EXISTING = 0x1u32,
        SPAWN_REUSE_OR_CREATE = 0x2u32,
    });
    crate :: c_enum ! (CameraInterTarget : u8 {
        CAM_TARGET_INITIAL = 0x1u8,
        CAM_TARGET_NEXT = 0x0u8,
        CAM_TARGET_PREV = 0x2u8,
    });
    crate :: c_enum ! (CameraInterType : u8 {
        CAM_INTER_LINEAR = 0x1u8,
        CAM_INTER_NONE = 0x0u8,
        CAM_INTER_SLERP_EYE = 0x3u8,
        CAM_INTER_SLERP_TARGET = 0x4u8,
        CAM_INTER_SPLINE = 0x2u8,
    });
    crate :: c_enum ! (CameraType : u8 {
        CAM_DATA = 0x4u8,
        CAM_FIXED = 0x0u8,
        CAM_GAME = 0x3u8,
        CAM_INITIAL = 0x2u8,
        CAM_MOTION = 0x1u8,
    });
    crate :: c_enum ! (ControlCustomParamType : u8 {
        CUSTOM_ENABLE_CAMERA_LINK = 0x4u8,
        CUSTOM_NONE = 0x0u8,
        CUSTOM_SEND_HAP_SIGNAL = 0x2u8,
        CUSTOM_SET_NEAR_CLIP_001 = 0x3u8,
        CUSTOM_SET_NEAR_CLIP_01 = 0x6u8,
        CUSTOM_SET_STA1_BIT6 = 0x5u8,
    });
    crate :: c_enum ! (ControlUnionType : u32 {
        CTRL_BASIC = 0x0u32,
        CTRL_BRANCH = 0x1u32,
        CTRL_CUSTOM_PARAM = 0x4u32,
        CTRL_EXEC_EVENT = 0x5u32,
        CTRL_JUMP_CUT = 0x2u32,
        CTRL_SLOW = 0x3u32,
    });
    crate :: c_enum ! (DataIdType : u32 {
        EVENT = 0x0u32,
        NONE = 0x3u32,
        PHASE_EVENT = 0x2u32,
        ROOM_EVENT = 0x1u32,
    });
    crate :: c_enum ! (EaseType : u8 {
        EASE_IN_COSINE = 0x1u8,
        EASE_IN_OUT = 0x3u8,
        EASE_LINEAR = 0x0u8,
        EASE_OUT_SINE = 0x2u8,
    });
    crate :: c_enum ! (GraphicUnionType : u32 {
        GRAPHIC_FADE = 0x2u32,
        GRAPHIC_FILTER = 0x0u32,
        GRAPHIC_FOCUS = 0x1u32,
    });
    crate :: c_enum ! (ModelControlType : u32 {
        MODEL_CTRL_CULLING = 0x3u32,
        MODEL_CTRL_MESH_VISIBILITY = 0x0u32,
        MODEL_CTRL_PATTERN = 0x2u32,
        MODEL_CTRL_UNIQUE_PARAM = 0x1u32,
    });
    crate :: c_enum ! (PlayMode : u32 {
        PLAY_CUT_ONLY = 0x4u32,
        PLAY_EDITOR_A = 0x5u32,
        PLAY_EDITOR_B = 0x6u32,
        PLAY_NONE = 0x7u32,
        PLAY_NORMAL = 0x0u32,
        PLAY_PREVIEW = 0x1u32,
        PLAY_SUB_EVENT = 0x2u32,
    });
    crate :: c_enum ! (ProgressFlags : u32 {
        PROG_BIT_21 = 0x200000u32,
        PROG_CHAIN_NEXT_REQUESTED = 0x400000u32,
        PROG_CHAIN_NEXT_STARTED = 0x800000u32,
        PROG_CUT_JUMPED = 0x8000000u32,
        PROG_CUT_JUMP_PENDING = 0x20000000u32,
        PROG_DEBUG_MANUAL_STEP = 0x20u32,
        PROG_DEBUG_PAUSED_INIT = 0x8u32,
        PROG_FINISHED = 0x80u32,
        PROG_FORCE_STOP = 0x20000u32,
        PROG_FRAME_HELD = 0x40u32,
        PROG_NONE = 0x0u32,
        PROG_SEEKED = 0x4u32,
        PROG_SEEK_PENDING = 0x2u32,
        PROG_SKIPPING = 0x1000u32,
        PROG_SKIP_PENDING = 0x800u32,
        PROG_SKIP_REQUESTED = 0x400u32,
        PROG_WAS_SKIPPED = 0x4000u32,
    });
    crate :: c_enum ! (ReadUnitDebugState : u32 {
        DEBUG_FAILED = 0x8u32,
        DEBUG_IDLE = 0x1u32,
        DEBUG_LOAD_ACTORS = 0x5u32,
        DEBUG_LOAD_EFFECT = 0x4u32,
        DEBUG_LOAD_MOVIE = 0x2u32,
        DEBUG_LOAD_SECTIONS = 0x3u32,
        DEBUG_LOAD_SUBTITLES_SOUND = 0x6u32,
        DEBUG_READY = 0x7u32,
        DEBUG_WAIT_MOVIE_RELEASE = 0x0u32,
    });
    crate :: c_enum ! (ReadUnitExternalState : u32 {
        EXT_FAILED = 0x5u32,
        EXT_IDLE = 0x0u32,
        EXT_LOAD_ACTORS = 0x2u32,
        EXT_LOAD_SUBTITLES_SOUND = 0x3u32,
        EXT_OPEN_AND_PARSE = 0x1u32,
        EXT_READY = 0x4u32,
    });
    crate :: c_enum ! (ReadUnitFlags : u32 {
        READ_BEGIN_LOAD = 0x1u32,
        READ_DUMMY_MOVIE = 0x80000000u32,
        READ_HAS_EFF = 0x10u32,
        READ_HAS_EVN = 0x2u32,
        READ_HAS_EVT = 0x4u32,
        READ_IS_MOVIE = 0x8u32,
        READ_NONE = 0x0u32,
    });
    crate :: c_enum ! (ReadUnitNormState : u32 {
        NORM_FAILED = 0x9u32,
        NORM_IDLE = 0x0u32,
        NORM_LOAD_ACTORS = 0x6u32,
        NORM_LOAD_EFFECT = 0x4u32,
        NORM_LOAD_EVN = 0x2u32,
        NORM_LOAD_EVT = 0x3u32,
        NORM_LOAD_MOVIE = 0x1u32,
        NORM_LOAD_SUBTITLES_SOUND = 0x7u32,
        NORM_PARSE_SCENE = 0x5u32,
        NORM_READY = 0x8u32,
    });
    crate :: c_enum ! (ScrType : u32 {
        SCR_LAYER_ACT = 0x1u32,
        SCR_MESH_VISIBILITY = 0x0u32,
    });
    crate :: c_enum ! (UiActMode : u32 {
        UI_DESTROY = 0x2u32,
        UI_HIDE = 0x1u32,
        UI_SHOW = 0x0u32,
        UI_WAIT_ACTIVE = 0x3u32,
    });
    crate :: c_enum ! (UiActType : u32 {
        UI_AREA_NAME = 0x2u32,
        UI_BOSS_HP_GAUGE = 0x8u32,
        UI_END_ROLL_MODE = 0x9u32,
        UI_EVENT_LOGO = 0x7u32,
        UI_GLOBAL_FILTER_MASK = 0x6u32,
        UI_HACKING_FILTER = 0x3u32,
        UI_LOADING_IMAGE = 0x4u32,
        UI_POD_TALK_NOISE = 0x1u32,
        UI_STAFF_TELOP = 0xbu32,
        UI_SUBTITLE = 0x0u32,
        UI_SUBTITLE_EV = 0xcu32,
        UI_SUBTITLE_VISIBLE = 0xau32,
        UI_SUBTITLE_VISIBLE_ANIM = 0x5u32,
    });
    crate :: c_enum ! (VibType : u8 {
        VIB_ENVELOPE = 0x0u8,
        VIB_PATTERN = 0x1u8,
    });
    crate :: c_enum ! (WorkFlags : u32 {
        WORK_ACTIVE = 0x1u32,
        WORK_CAMERA_LINK_STOPPING = 0x10000u32,
        WORK_HAS_WORLD_OFFSET = 0x10u32,
        WORK_KEEP_LOADED = 0x2u32,
        WORK_NONE = 0x0u32,
        WORK_PLAY_REQUESTED = 0x4u32,
        WORK_SHADOWED = 0x80000000u32,
    });
    crate :: c_enum ! (WorkState : u32 {
        EMPTY = 0x0u32,
        FAILED = 0x6u32,
        LOADED = 0x2u32,
        LOADING = 0x1u32,
        RELEASING = 0x5u32,
        RUNNING = 0x3u32,
        STOPPING = 0x4u32,
    });
}
pub mod FileRead {
    crate :: c_enum ! (FM_GarbageCollectorState : u32 {
        GC_STATE_INACTIVE = 0x0u32,
        GC_STATE_TRIGGERED = 0x1u32,
    });
    crate :: c_enum ! (FileLoadFlags : u32 {
        FLAG_ALLOCATE_FROM_HEAP_TOP = 0x20u32,
        FLAG_IS_VOLATILE = 0x8u32,
        FLAG_KEEP_LOADED = 0x10u32,
        FLAG_MEMORY_ALLOC_ERROR = 0x4u32,
        FLAG_READ_END_CALLED = 0x2u32,
        FLAG_UNLOAD_REQUESTED = 0x1u32,
    });
    crate :: c_enum ! (FileLoadStage : u32 {
        IDLE = 0x0u32,
        LOADED = 0x8u32,
        NOT_FOUND = 0x9u32,
        READING = 0x3u32,
        READ_CANCEL = 0x6u32,
        READ_CANCEL_WAIT = 0x7u32,
        READ_START = 0x2u32,
        RELEASE_START = 0xau32,
        RELEASING = 0xbu32,
        REQUESTED = 0x1u32,
        USE_READY_START = 0x4u32,
        USE_READY_WAIT = 0x5u32,
    });
    crate :: c_enum ! (FileLoadType : u32 {
        FILE_TYPE_CORE = 0x1u32,
        FILE_TYPE_EVENT = 0x4u32,
        FILE_TYPE_LOWEST_PRIORITY = 0x7u32,
        FILE_TYPE_OBJECT = 0x3u32,
        FILE_TYPE_PHASE = 0x8u32,
        FILE_TYPE_STAGE = 0x2u32,
        FILE_TYPE_UI = 0x5u32,
        FILE_TYPE_UNKNOWN = 0x0u32,
    });
}
pub mod Font {
    crate :: c_enum ! (FontAlignFlags : u32 {
        ALIGN_BOTTOM = 0x8000000u32,
        ALIGN_RIGHT = 0x20000000u32,
        AUTO_SHRINK = 0x40000u32,
        CENTER_LINES = 0x400000u32,
        CENTER_X = 0x40000000u32,
        CENTER_Y = 0x10000000u32,
        JUSTIFY = 0x80000u32,
        OFFSET_CENTER_X = 0x4000000u32,
        OFFSET_CENTER_Y = 0x1000000u32,
        OFFSET_LEFT_X = 0x2000000u32,
        OFFSET_TOP_Y = 0x800000u32,
    });
    crate :: c_enum ! (FontCharFlags : u32 {
        CLIPPED_Y = 0x2000000u32,
        FORCE_NEW_BATCH = 0x10000000u32,
        HIDDEN = 0x80000000u32,
        WHITESPACE = 0x4000000u32,
    });
}
pub mod mruby {
    pub mod mruby_h {
        pub mod object_h {
            pub mod defines {
                crate :: c_enum ! (define_MRB_GC_BLACK : u8 {
                    MRB_GC_BLACK = 0x4u8,
                });
                crate :: c_enum ! (define_MRB_GC_COLOR_MASK : u8 {
                    MRB_GC_COLOR_MASK = 0x7u8,
                });
                crate :: c_enum ! (define_MRB_GC_GRAY : u8 {
                    MRB_GC_GRAY = 0x0u8,
                });
                crate :: c_enum ! (define_MRB_GC_WHITES : u8 {
                    MRB_GC_WHITES = 0x3u8,
                });
                crate :: c_enum ! (define_MRB_GC_WHITE_A : u8 {
                    MRB_GC_WHITE_A = 0x1u8,
                });
                crate :: c_enum ! (define_MRB_GC_WHITE_B : u8 {
                    MRB_GC_WHITE_B = 0x2u8,
                });
            }
        }
        pub mod defines {
            crate :: c_enum ! (define_MRB_FIXED_STATE_ATEXIT_STACK_SIZE : u8 {
                MRB_FIXED_STATE_ATEXIT_STACK_SIZE = 0x5u8,
            });
            crate :: c_enum ! (define_MRB_GC_ARENA_SIZE : u8 {
                MRB_GC_ARENA_SIZE = 0x64u8,
            });
        }
        crate :: c_enum ! (call_type : u32 {
            CALL_FCALL = 0x1u32,
            CALL_PUBLIC = 0x0u32,
            CALL_TYPE_MAX = 0x3u32,
            CALL_VCALL = 0x2u32,
        });
        crate :: c_enum ! (gc_state : u32 {
            GC_STATE_MARK = 0x1u32,
            GC_STATE_ROOT = 0x0u32,
            GC_STATE_SWEEP = 0x2u32,
        });
        crate :: c_enum ! (irep_pool_type : u8 {
            IREP_TT_FIXNUM = 0x1u8,
            IREP_TT_FLOAT = 0x2u8,
            IREP_TT_STRING = 0x0u8,
        });
        crate :: c_enum ! (mrb_fiber_state : u32 {
            MRB_FIBER_CREATED = 0x0u32,
            MRB_FIBER_RESUMING = 0x2u32,
            MRB_FIBER_RUNNING = 0x1u32,
            MRB_FIBER_SUSPENDED = 0x3u32,
            MRB_FIBER_TERMINATED = 0x5u32,
            MRB_FIBER_TRANSFERRED = 0x4u32,
        });
        crate :: c_enum ! (mrb_irep_flags : u8 {
            MRB_ISEQ_NO_FREE = 0x1u8,
        });
    }
    pub mod mrbconf_h {
        pub mod defines {
            crate :: c_enum ! (define_FALSE : u8 {
                FALSE = 0x0u8,
            });
            crate :: c_enum ! (define_TRUE : u8 {
                TRUE = 0x1u8,
            });
        }
    }
    pub mod boxing_no_h {
        pub mod defines {
            crate :: c_enum ! (define_MRB_FIXNUM_SHIFT : u8 {
                MRB_FIXNUM_SHIFT = 0x0u8,
            });
        }
    }
    pub mod compile_h {
        crate :: c_enum ! (mrb_lex_state_enum : u32 {
            EXPR_ARG = 0x4u32,
            EXPR_BEG = 0x0u32,
            EXPR_CLASS = 0x9u32,
            EXPR_CMDARG = 0x5u32,
            EXPR_DOT = 0x8u32,
            EXPR_END = 0x1u32,
            EXPR_ENDARG = 0x2u32,
            EXPR_ENDFN = 0x3u32,
            EXPR_FNAME = 0x7u32,
            EXPR_MAX_STATE = 0xbu32,
            EXPR_MID = 0x6u32,
            EXPR_VALUE = 0xau32,
        });
        crate :: c_enum ! (mrb_parser_state_flags : u8 {
            capture_errors = 0x2u8,
            no_optimize = 0x1u8,
        });
        crate :: c_enum ! (mrbc_context_flags : u8 {
            capture_errors = 0x1u8,
            dump_result = 0x2u8,
            keep_lv = 0x8u8,
            no_exec = 0x4u8,
            no_optimize = 0x10u8,
        });
    }
}
pub mod ObjReadSystem {
    crate :: c_enum ! (ObjReadWorkFlags : u32 {
        DAT_READ_END = 0x10u32,
        DAT_USE_READY = 0x4u32,
        DTT_READ_END = 0x20u32,
        DTT_USE_READY = 0x8u32,
        HAS_DTT = 0x1u32,
        NO_DTT = 0x2u32,
        READ_END_CALLED = 0x80000000u32,
        USE_READY_START_CALLED = 0x40000000u32,
    });
}
pub mod zlib {
    pub mod inftrees_h {
        crate :: c_enum ! (codetype : u32 {
            CODES = 0x0u32,
            DISTS = 0x2u32,
            LENS = 0x1u32,
        });
    }
}
crate :: c_enum ! (CriFsLoaderPriority : u32 { });
